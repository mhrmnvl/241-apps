use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::student_parents::domain::{StudentParentDto, UpdateStudentParentInput};
use crate::modules::student_parents::repo;
use crate::modules::student_parents::use_cases::{decorate_one, not_found_error};
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    id: Uuid,
    input: UpdateStudentParentInput,
) -> Result<StudentParentDto, AppError> {
    let row = repo::update(&state.pool, id, &input)
        .await?
        .ok_or_else(|| not_found_error(id))?;
    decorate_one(state, row).await
}
