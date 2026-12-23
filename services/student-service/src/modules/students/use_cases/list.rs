use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;

use crate::modules::students::domain::StudentDto;
use crate::modules::students::domain::sort::sort_students;
use crate::modules::students::domain::update_inputs::ListStudentsFilter;
use crate::modules::students::repo::queries::{self, ListDbSpec};
use crate::modules::students::use_cases::enrich::{decorate_students, filter_students};
use crate::state::StudentState;

pub(crate) struct ListStudentsResult {
    pub items: Vec<StudentDto>,
    pub total: i64,
}

pub(crate) async fn execute(
    state: &StudentState,
    filter: &ListStudentsFilter,
    page: NormalizedPagination,
) -> Result<ListStudentsResult, AppError> {
    let spec = ListDbSpec {
        status: filter.status,
        grade_id: filter.grade_id,
        semester_id: filter.semester_id,
        classroom_id: filter.classroom_id,
    };
    let rows = queries::list_with_enrollments(&state.pool, &spec).await?;
    let decorated = decorate_students(state, rows).await?;
    let mut filtered = filter_students(decorated, filter.search.as_deref(), filter.is_active);
    sort_students(&mut filtered, filter.sort_by, filter.sort_order);

    let total = i64::try_from(filtered.len()).unwrap_or(i64::MAX);
    let offset = usize::try_from(page.offset).unwrap_or(usize::MAX);
    let limit = usize::try_from(page.limit).unwrap_or(0);
    let items = if offset >= filtered.len() {
        Vec::new()
    } else {
        filtered
            .into_iter()
            .skip(offset)
            .take(limit)
            .map(|item| StudentDto {
                personal: None,
                ..item
            })
            .collect()
    };
    Ok(ListStudentsResult { items, total })
}
