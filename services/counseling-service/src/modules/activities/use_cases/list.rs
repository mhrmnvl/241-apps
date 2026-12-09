use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;

use crate::modules::activities::repo::{self, ListActivitiesFilter};
use crate::modules::activities::use_cases::ActivityDto;
use crate::state::CounselingState;

pub(crate) struct PagedActivities {
    pub items: Vec<ActivityDto>,
    pub total: i64,
}

pub(crate) async fn execute(
    state: &CounselingState,
    filter: &ListActivitiesFilter,
    page: NormalizedPagination,
) -> Result<PagedActivities, AppError> {
    let (records, total) = repo::activities::list_paged(&state.pool, filter, page).await?;
    let items = records.into_iter().map(ActivityDto::from).collect();
    Ok(PagedActivities { items, total })
}
