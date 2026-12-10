use platform_core::error::AppError;

use crate::modules::student_parents::domain::{CreateStudentParentInput, StudentParentDto};
use crate::modules::student_parents::repo;
use crate::modules::student_parents::use_cases::decorate_one;
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    input: CreateStudentParentInput,
) -> Result<StudentParentDto, AppError> {
    let row = repo::create(&state.pool, &input).await?;
    decorate_one(state, row).await
}
