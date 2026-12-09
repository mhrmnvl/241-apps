use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::parents::domain::{ParentDto, ParentStudentLinkDto};
use crate::modules::parents::repo;
use crate::modules::parents::use_cases::{decorate_one, not_found_error};
use crate::state::StudentState;

pub(crate) async fn execute(state: &StudentState, id: Uuid) -> Result<ParentDto, AppError> {
    let row = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| not_found_error(id))?;
    let links = repo::list_student_links(&state.pool, id)
        .await?
        .into_iter()
        .map(|item| ParentStudentLinkDto {
            student_id: item.student_id,
            is_primary: item.is_primary,
        })
        .collect();
    decorate_one(state, row, None, Some(links)).await
}
