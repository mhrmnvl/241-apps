use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, SortOrder};
use uuid::Uuid;

use crate::modules::letters::domain::{LetterSortBy, LetterStatus, LetterType};
use crate::modules::letters::repo;
use crate::modules::letters::use_cases::dto::LetterSummaryDto;
use crate::modules::letters::use_cases::mappers::map_letter_summary;
use crate::modules::letters::use_cases::resolve_user_names_best_effort;
use crate::state::CounselingState;

pub(crate) struct ListLettersFilter {
    pub letter_type: Option<LetterType>,
    pub status: Option<LetterStatus>,
    pub student_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub letter_year: Option<i32>,
    pub activity_id: Option<Uuid>,
    pub search: Option<String>,
    pub sort_by: LetterSortBy,
    pub sort_order: SortOrder,
}

pub(crate) struct PagedLettersResult {
    pub items: Vec<LetterSummaryDto>,
    pub total: i64,
}

pub(crate) async fn execute(
    state: &CounselingState,
    filter: &ListLettersFilter,
    page: NormalizedPagination,
) -> Result<PagedLettersResult, AppError> {
    let (rows, total) = repo::queries::list_letters_paged(&state.pool, filter, page).await?;
    let user_ids: Vec<Uuid> = rows.iter().map(|r| r.created_by_user_id).collect();
    let names = resolve_user_names_best_effort(state, &user_ids).await;
    let items = rows
        .into_iter()
        .map(|row| map_letter_summary(row, &names))
        .collect();
    Ok(PagedLettersResult { items, total })
}
