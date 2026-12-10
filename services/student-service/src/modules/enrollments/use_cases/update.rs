use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments::domain::{EnrollmentDto, UpdateEnrollmentInput};
use crate::modules::enrollments::repo::commands;
use crate::modules::enrollments::use_cases::enrich::decorate_one;
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    id: Uuid,
    input: UpdateEnrollmentInput,
) -> Result<EnrollmentDto, AppError> {
    let validated = input.validate()?;
    let row = commands::update_enrollment(&state.pool, id, &validated)
        .await?
        .ok_or_else(|| AppError::not_found(format!("StudentEnrollment {id} not found")))?;
    decorate_one(state, row).await
}
