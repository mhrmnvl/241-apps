use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments::domain::{
    EnrollmentDto, EnrollmentStatus, TransferEnrollmentInput,
};
use crate::modules::enrollments::repo::{self, commands, queries, tx_queries};
use crate::modules::enrollments::use_cases::check_capacity_in_tx;
use crate::modules::enrollments::use_cases::enrich::decorate_one;
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    enrollment_id: Uuid,
    input: TransferEnrollmentInput,
) -> Result<EnrollmentDto, AppError> {
    let pre = queries::find_raw_by_id(&state.pool, enrollment_id)
        .await?
        .ok_or_else(|| {
            AppError::not_found(format!("StudentEnrollment {enrollment_id} not found"))
        })?;
    require_active(&pre.status)?;

    let capacity =
        fetch_target_capacity(state, pre.classroom_id, input.target_classroom_id).await?;
    apply_transfer_in_tx(state, enrollment_id, pre.semester_id, capacity, &input).await?;

    let row = queries::find_by_id(&state.pool, enrollment_id)
        .await?
        .ok_or_else(|| AppError::internal("transferred enrollment missing"))?;
    decorate_one(state, row).await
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

async fn fetch_target_capacity(
    state: &StudentState,
    current_classroom_id: Uuid,
    target_classroom_id: Uuid,
) -> Result<i32, AppError> {
    if current_classroom_id == target_classroom_id {
        return Ok(0);
    }
    Ok(state
        .academic_lookup
        .find_classroom_detail(target_classroom_id)
        .await?
        .map_or(0, |detail| detail.capacity))
}

async fn apply_transfer_in_tx(
    state: &StudentState,
    enrollment_id: Uuid,
    pre_semester_id: Uuid,
    capacity: i32,
    input: &TransferEnrollmentInput,
) -> Result<(), AppError> {
    let mut tx = state.pool.begin().await?;
    if capacity > 0 {
        repo::acquire_capacity_lock(&mut tx, input.target_classroom_id, pre_semester_id).await?;
    }

    let current = tx_queries::find_by_id_for_update(&mut tx, enrollment_id)
        .await?
        .ok_or_else(|| {
            AppError::not_found(format!("StudentEnrollment {enrollment_id} not found"))
        })?;
    require_active(&current.status)?;

    let incoming = i64::from(current.classroom_id != input.target_classroom_id);
    if incoming > 0 && capacity > 0 && current.semester_id != pre_semester_id {
        repo::acquire_capacity_lock(&mut tx, input.target_classroom_id, current.semester_id)
            .await?;
    }
    check_capacity_in_tx(
        &mut tx,
        input.target_classroom_id,
        current.semester_id,
        capacity,
        incoming,
    )
    .await?;

    commands::transfer_in_tx(
        &mut tx,
        enrollment_id,
        input.target_classroom_id,
        input.note.as_deref(),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
