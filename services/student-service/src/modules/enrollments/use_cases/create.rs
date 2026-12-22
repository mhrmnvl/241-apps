use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments::domain::CreateEnrollmentInput;
use crate::modules::enrollments::repo::{self, commands, tx_queries};
use crate::modules::enrollments::use_cases::check_capacity_in_tx;
use crate::state::StudentState;

pub(crate) async fn create_raw(
    state: &StudentState,
    input: CreateEnrollmentInput,
) -> Result<Uuid, AppError> {
    let capacity = state
        .academic_lookup
        .find_classroom_detail(input.classroom_id)
        .await?
        .map_or(0, |detail| detail.capacity);

    let mut tx = state.pool.begin().await?;
    if capacity > 0 {
        repo::acquire_capacity_lock(&mut tx, input.classroom_id, input.semester_id).await?;
    }

    if tx_queries::find_live_duplicate_in_tx(&mut tx, input.student_id, input.semester_id)
        .await?
        .is_some()
    {
        return Err(duplicate_error());
    }

    check_capacity_in_tx(&mut tx, input.classroom_id, input.semester_id, capacity, 1).await?;

    let id = if let Some(soft_deleted_id) =
        tx_queries::find_soft_deleted_in_tx(&mut tx, input.student_id, input.semester_id).await?
    {
        commands::restore_in_tx(&mut tx, soft_deleted_id, input.classroom_id)
            .await?
            .ok_or_else(duplicate_error)?
    } else {
        commands::insert_in_tx(
            &mut tx,
            input.student_id,
            input.classroom_id,
            input.semester_id,
        )
        .await?
    };

    tx.commit().await?;
    Ok(id)
}

fn duplicate_error() -> AppError {
    AppError::conflict(
        "DUPLICATE_ENROLLMENT",
        "Student is already enrolled in this semester",
    )
}
