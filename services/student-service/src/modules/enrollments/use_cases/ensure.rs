use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments::domain::{CreateEnrollmentInput, TransferEnrollmentInput};
use crate::modules::enrollments::repo::queries;
use crate::modules::enrollments::use_cases::{create, transfer};
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    student_id: Uuid,
    classroom_id: Uuid,
) -> Result<(), AppError> {
    let Some(active_semester) = state.academic_lookup.find_active_semester().await? else {
        return Ok(());
    };

    let existing =
        queries::find_live_duplicate(&state.pool, student_id, active_semester.id).await?;
    match existing {
        None => enroll_in_semester(state, student_id, classroom_id, active_semester.id).await,
        Some(row) if row.classroom_id == classroom_id => Ok(()),
        Some(row) => transfer_to_classroom(state, row.id, classroom_id).await,
    }
}

async fn enroll_in_semester(
    state: &StudentState,
    student_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<(), AppError> {
    create::create_raw(
        state,
        CreateEnrollmentInput {
            student_id,
            classroom_id,
            semester_id,
        },
    )
    .await?;
    Ok(())
}

async fn transfer_to_classroom(
    state: &StudentState,
    enrollment_id: Uuid,
    target_classroom_id: Uuid,
) -> Result<(), AppError> {
    transfer::transfer_raw(
        state,
        enrollment_id,
        TransferEnrollmentInput {
            target_classroom_id,
            note: None,
        },
    )
    .await?;
    Ok(())
}
