use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::graduations::domain::{StudentGraduationDto, UpdateStudentGraduationInput};
use crate::modules::graduations::repo::commands;
use crate::modules::graduations::use_cases::{decorate_one, not_found_error};
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    id: Uuid,
    input: UpdateStudentGraduationInput,
) -> Result<StudentGraduationDto, AppError> {
    let validated = input.validate()?;
    let row = commands::update_graduation(&state.pool, id, &validated)
        .await?
        .ok_or_else(not_found_error)?;
    decorate_one(state, row).await
}
