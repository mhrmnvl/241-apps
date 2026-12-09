use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;

use crate::modules::parents::domain::{ListParentsFilter, ParentDto};
use crate::modules::parents::repo;
use crate::modules::parents::use_cases::decorate_list;
use crate::state::StudentState;

pub(crate) struct ListParentsResult {
    pub items: Vec<ParentDto>,
    pub total: i64,
}

pub(crate) async fn execute(
    state: &StudentState,
    filter: &ListParentsFilter,
    page: NormalizedPagination,
) -> Result<ListParentsResult, AppError> {
    let (rows, total) = repo::list(&state.pool, filter, page).await?;
    let items = decorate_list(state, rows).await?;
    Ok(ListParentsResult { items, total })
}
