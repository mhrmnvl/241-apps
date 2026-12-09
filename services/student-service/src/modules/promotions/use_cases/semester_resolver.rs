use std::cmp::Reverse;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::promotions::domain::assert_different_years;
use crate::modules::promotions::repo;
use crate::platform::academic_types::SemesterContext;
use crate::state::StudentState;

pub(crate) struct ResolvedPromotionSemesters {
    pub source: SemesterContext,
    pub target: SemesterContext,
}

pub(crate) async fn resolve_source(
    state: &StudentState,
    source_academic_year_id: Uuid,
    target_academic_year_id: Uuid,
) -> Result<SemesterContext, AppError> {
    assert_different_years(source_academic_year_id, target_academic_year_id)?;

    let mut semesters = state
        .academic_lookup
        .list_semesters_by_academic_year(source_academic_year_id)
        .await?;
    semesters.sort_by_key(|semester| Reverse(semester.sequence));

    if !semesters.is_empty() {
        let semester_ids: Vec<Uuid> = semesters.iter().map(|semester| semester.id).collect();
        let enrolled_ids = repo::list_enrolled_semester_ids(&state.pool, &semester_ids).await?;
        if let Some(latest) = semesters
            .iter()
            .find(|semester| enrolled_ids.contains(&semester.id))
        {
            return Ok(latest.clone());
        }
    }

    let year_name = resolve_year_name(state, source_academic_year_id).await?;
    if semesters.is_empty() {
        return Err(AppError::bad_request(format!(
            "Academic year {year_name} has no semester to promote students from."
        )));
    }
    Err(AppError::bad_request(format!(
        "Academic year {year_name} has no students enrolled in any of its semesters, so there is nobody to promote."
    )))
}

pub(crate) async fn resolve_both(
    state: &StudentState,
    source_academic_year_id: Uuid,
    target_academic_year_id: Uuid,
) -> Result<ResolvedPromotionSemesters, AppError> {
    let source = resolve_source(state, source_academic_year_id, target_academic_year_id).await?;

    let mut target_semesters = state
        .academic_lookup
        .list_semesters_by_academic_year(target_academic_year_id)
        .await?;
    target_semesters.sort_by_key(|semester| Reverse(semester.sequence));

    let Some(target) = target_semesters.pop() else {
        let year_name = resolve_year_name(state, target_academic_year_id).await?;
        return Err(AppError::bad_request(format!(
            "Academic year {year_name} has no semester to enroll students into. Create its first term before running the promotion."
        )));
    };

    Ok(ResolvedPromotionSemesters { source, target })
}

async fn resolve_year_name(
    state: &StudentState,
    academic_year_id: Uuid,
) -> Result<String, AppError> {
    let name = state
        .academic_lookup
        .find_academic_year(academic_year_id)
        .await?
        .map_or_else(|| academic_year_id.to_string(), |year| year.name);
    Ok(name)
}
