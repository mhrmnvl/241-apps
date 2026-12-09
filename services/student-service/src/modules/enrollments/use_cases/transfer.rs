use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments::domain::{
    EnrollmentDto, EnrollmentStatus, TransferEnrollmentInput,
};
use crate::modules::enrollments::repo::{self, commands, queries, tx_queries};
use crate::modules::enrollments::use_cases::enrich::decorate_one;
use crate::modules::enrollments::use_cases::{
    CapacityRetry, capacity_retry_needed, check_capacity_in_tx, fetch_classroom_capacity,
};
use crate::state::StudentState;

enum TransferAttempt {
    Done,
    Retry(CapacityRetry),
}

pub(crate) async fn execute(
    state: &StudentState,
    enrollment_id: Uuid,
    input: TransferEnrollmentInput,
) -> Result<EnrollmentDto, AppError> {
    transfer_raw(state, enrollment_id, input).await?;
    let row = queries::find_by_id(&state.pool, enrollment_id)
        .await?
        .ok_or_else(|| AppError::internal("transferred enrollment missing"))?;
    decorate_one(state, row).await
}

pub(crate) async fn transfer_raw(
    state: &StudentState,
    enrollment_id: Uuid,
    input: TransferEnrollmentInput,
) -> Result<(), AppError> {
    let pre = queries::find_raw_by_id(&state.pool, enrollment_id)
        .await?
        .ok_or_else(|| not_found(enrollment_id))?;
    require_active(&pre.status)?;

    let mut lock_semester = pre.semester_id;
    let mut capacity = if pre.classroom_id == input.target_classroom_id {
        None
    } else {
        Some(fetch_classroom_capacity(state, input.target_classroom_id).await?)
    };

    for _ in 0..2 {
        match try_transfer_in_tx(state, enrollment_id, lock_semester, capacity, &input).await? {
            TransferAttempt::Done => return Ok(()),
            TransferAttempt::Retry(retry) => {
                lock_semester = retry.semester_id;
                if retry.need_capacity {
                    capacity =
                        Some(fetch_classroom_capacity(state, input.target_classroom_id).await?);
                }
            }
        }
    }

    Err(AppError::conflict(
        "CONCURRENT_MODIFICATION",
        "Enrollment changed concurrently, please retry",
    ))
}

fn not_found(enrollment_id: Uuid) -> AppError {
    AppError::not_found(format!("StudentEnrollment {enrollment_id} not found"))
}

fn require_active(raw_status: &str) -> Result<(), AppError> {
    let status = EnrollmentStatus::parse(raw_status)?;
    if status != EnrollmentStatus::Active {
        return Err(AppError::bad_request(format!(
            "Cannot transfer: enrollment status is {status}"
        )));
    }
    Ok(())
}

async fn try_transfer_in_tx(
    state: &StudentState,
    enrollment_id: Uuid,
    lock_semester: Uuid,
    capacity: Option<i32>,
    input: &TransferEnrollmentInput,
) -> Result<TransferAttempt, AppError> {
    let mut tx = state.pool.begin().await?;
    if capacity.unwrap_or(0) > 0 {
        repo::acquire_capacity_lock(&mut tx, input.target_classroom_id, lock_semester).await?;
    }

    let current = tx_queries::find_by_id_for_update(&mut tx, enrollment_id)
        .await?
        .ok_or_else(|| not_found(enrollment_id))?;
    require_active(&current.status)?;

    let incoming = i64::from(current.classroom_id != input.target_classroom_id);
    if incoming > 0 {
        if let Some(retry) =
            capacity_retry_needed(capacity, Some(lock_semester), current.semester_id)
        {
            tx.rollback().await?;
            return Ok(TransferAttempt::Retry(retry));
        }
        check_capacity_in_tx(
            &mut tx,
            input.target_classroom_id,
            current.semester_id,
            capacity.unwrap_or(0),
            incoming,
        )
        .await?;
    }

    commands::transfer_in_tx(
        &mut tx,
        enrollment_id,
        input.target_classroom_id,
        input.note.as_deref(),
    )
    .await?;
    tx.commit().await?;
    Ok(TransferAttempt::Done)
}
