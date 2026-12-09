use platform_core::error::AppError;

use crate::modules::graduations::domain::{CreateStudentGraduationInput, StudentGraduationDto};
use crate::modules::graduations::repo::commands;
use crate::modules::graduations::use_cases::decorate_one;
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    input: CreateStudentGraduationInput,
) -> Result<StudentGraduationDto, AppError> {
    let validated = input.validate()?;
    let row = commands::create_graduation(&state.pool, &validated).await?;
    decorate_one(state, row).await
}
