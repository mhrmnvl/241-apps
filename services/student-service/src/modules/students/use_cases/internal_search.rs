use platform_core::error::AppError;
use platform_core::pagination::SortOrder;

use crate::modules::students::domain::StudentInternalSearchItemDto;
use crate::modules::students::domain::sort::sort_students;
use crate::modules::students::domain::update_inputs::InternalSearchFilter;
use crate::modules::students::repo::queries::{self, ListDbSpec};
use crate::modules::students::use_cases::enrich::{decorate_students, filter_students};
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    filter: &InternalSearchFilter,
) -> Result<Vec<StudentInternalSearchItemDto>, AppError> {
    let spec = ListDbSpec {
        status: filter.status,
        grade_id: filter.grade_id,
        semester_id: None,
        classroom_id: filter.classroom_id,
    };
    let rows = queries::list_with_enrollments(&state.pool, &spec).await?;
    let decorated = decorate_students(state, rows).await?;
    let mut filtered = filter_students(decorated, filter.search.as_deref(), None);
    sort_students(&mut filtered, None, SortOrder::Asc);

    Ok(filtered
        .into_iter()
        .take(filter.limit)
        .map(|student| StudentInternalSearchItemDto {
            id: student.id,
            user_id: student.user_id,
            nis: student.nis,
            nisn: student.nisn,
            status: student.status,
            grade_id: student.grade_id,
            grade_name: student.grade.map(|g| g.name),
            full_name: student.user.profile.and_then(|p| p.name),
        })
        .collect())
}
