use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use uuid::Uuid;

use crate::modules::enrollments::domain::{EnrollmentDto, ListEnrollmentsFilter};
use crate::modules::enrollments::repo::queries::{self, ListQuerySpec};
use crate::modules::enrollments::use_cases::enrich::decorate_enrollments;
use crate::state::StudentState;

pub(crate) struct ListEnrollmentsResult {
    pub items: Vec<EnrollmentDto>,
    pub total: i64,
}

enum TermFilter {
    Any,
    Empty,
    In(Vec<Uuid>),
}

pub(crate) async fn execute(
    state: &StudentState,
    filter: &ListEnrollmentsFilter,
    page: NormalizedPagination,
) -> Result<ListEnrollmentsResult, AppError> {
    let term_filter = resolve_term_filter(state, filter).await?;
    let semester_ids = match term_filter {
        TermFilter::Empty => {
            return Ok(ListEnrollmentsResult {
                items: Vec::new(),
                total: 0,
            });
        }
        TermFilter::Any => None,
        TermFilter::In(ids) => Some(ids),
    };

    let spec = ListQuerySpec {
        student_id: filter.student_id,
        classroom_id: filter.classroom_id,
        status: filter.status,
        semester_ids: semester_ids.as_deref(),
    };
    let (rows, total) = queries::list(&state.pool, &spec, page).await?;
    let items = decorate_enrollments(state, rows).await?;
    Ok(ListEnrollmentsResult { items, total })
}

async fn resolve_term_filter(
    state: &StudentState,
    filter: &ListEnrollmentsFilter,
) -> Result<TermFilter, AppError> {
    let scoped = filter.academic_year_id.is_some() || filter.student_id.is_some();
    let resolved_semester = if let Some(sid) = filter.semester_id {
        Some(sid)
    } else if scoped {
        None
    } else {
        state
            .academic_lookup
            .find_active_semester()
            .await?
            .map(|sem| sem.id)
    };

    let Some(ay_id) = filter.academic_year_id else {
        return Ok(resolved_semester.map_or(TermFilter::Any, |sid| TermFilter::In(vec![sid])));
    };

    let ay_semesters: Vec<Uuid> = state
        .academic_lookup
        .list_semesters_by_academic_year(ay_id)
        .await?
        .into_iter()
        .map(|sem| sem.id)
        .collect();

    if ay_semesters.is_empty() {
        return Ok(TermFilter::Empty);
    }
    match resolved_semester {
        None => Ok(TermFilter::In(ay_semesters)),
        Some(sid) if ay_semesters.contains(&sid) => Ok(TermFilter::In(vec![sid])),
        Some(_) => Ok(TermFilter::Empty),
    }
}
