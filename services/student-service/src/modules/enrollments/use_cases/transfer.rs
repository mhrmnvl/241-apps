use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments::domain::{
    ClassSeats, EnrollmentDto, EnrollmentStatus, Placement, TransferEnrollmentInput,
};
use crate::modules::enrollments::repo::{self, commands, queries, tx_queries};
use crate::modules::enrollments::use_cases::enrich::decorate_one;
use crate::modules::enrollments::use_cases::place::{check_seats_in_tx, load_seats};
use crate::modules::enrollments::use_cases::{CapacityRetry, capacity_retry_needed};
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
    let mut seats = if pre.classroom_id == input.target_classroom_id {
        None
    } else {
        Some(load_seats(state, [input.target_classroom_id]).await?)
    };

    for _ in 0..2 {
        match try_transfer_in_tx(state, enrollment_id, lock_semester, seats.as_ref(), &input)
            .await?
        {
            TransferAttempt::Done => return Ok(()),
            TransferAttempt::Retry(retry) => {
                lock_semester = retry.semester_id;
                if retry.need_capacity {
                    seats = Some(load_seats(state, [input.target_classroom_id]).await?);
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

pub(super) fn require_active(raw_status: &str) -> Result<(), AppError> {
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
    seats: Option<&HashMap<Uuid, ClassSeats>>,
    input: &TransferEnrollmentInput,
) -> Result<TransferAttempt, AppError> {
    let mut tx = state.pool.begin().await?;
    if seats.is_some() {
        repo::acquire_capacity_lock(&mut tx, input.target_classroom_id, lock_semester).await?;
    }

    let current = tx_queries::find_by_id_for_update(&mut tx, enrollment_id)
        .await?
        .ok_or_else(|| not_found(enrollment_id))?;
    require_active(&current.status)?;

    if current.classroom_id != input.target_classroom_id {
        if let Some(retry) =
            capacity_retry_needed(seats.is_some(), Some(lock_semester), current.semester_id)
        {
            tx.rollback().await?;
            return Ok(TransferAttempt::Retry(retry));
        }
        let arriving = [Placement {
            student_id: current.student_id,
            classroom_id: input.target_classroom_id,
            semester_id: current.semester_id,
        }];
        if let Some(seats) = seats {
            check_seats_in_tx(&mut tx, &arriving, seats).await?;
        }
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
