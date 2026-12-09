use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, SortOrder};
use uuid::Uuid;

use crate::modules::cases::domain::{CaseCategory, CaseSortBy, CaseStatus};
use crate::modules::cases::repo;
use crate::modules::cases::use_cases::dto::{CaseDto, map_case_dto};
use crate::modules::cases::use_cases::resolve_user_names;
use crate::state::CounselingState;

#[derive(Debug, Clone, Default)]
pub(crate) struct ListCasesFilter {
    pub student_id: Option<Uuid>,
    pub category: Option<CaseCategory>,
    pub status: Option<CaseStatus>,
    pub assigned_counselor_user_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub search: Option<String>,
    pub sort_by: CaseSortBy,
    pub sort_order: SortOrder,
}

pub(crate) struct PagedCases {
    pub items: Vec<CaseDto>,
    pub total: i64,
}

pub(crate) async fn execute(
    state: &CounselingState,
    filter: &ListCasesFilter,
    page: NormalizedPagination,
) -> Result<PagedCases, AppError> {
    let (records, total) = repo::queries::list_paged(&state.pool, filter, page).await?;
    let user_ids: Vec<Uuid> = records
        .iter()
        .filter_map(|r| r.assigned_counselor_user_id)
        .collect();
    let names = resolve_user_names(state, &user_ids).await?;
    let items = records
        .into_iter()
        .map(|record| map_case_dto(record, &names))
        .collect();
    Ok(PagedCases { items, total })
}
