use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use super::nis_plan::build_nis_plan;
use crate::modules::enrollments::domain::dto_nis::{
    NisPreviewDto, NisPreviewRowDto, NisSkippedDto,
};
use crate::state::AdmissionState;

pub(in crate::modules::enrollments) async fn preview_nis(
    state: &AdmissionState,
    academic_year_id: Uuid,
) -> Result<NisPreviewDto, AppError> {
    let built = build_nis_plan(state, academic_year_id).await?;
    let by_id: HashMap<Uuid, _> = built
        .candidates
        .iter()
        .map(|c| (c.application_id, c))
        .collect();
    let rows = built
        .plan
        .assignments
        .into_iter()
        .filter_map(|a| {
            let c = by_id.get(&a.application_id)?;
            let grade_level = c.grade_level?;
            let changed = a.previous.as_deref().is_some_and(|p| p != a.nis);
            Some(NisPreviewRowDto {
                application_id: a.application_id,
                applicant_name: c.full_name.clone(),
                registration_number: c.registration_number.clone(),
                grade_level,
                previous: a.previous,
                nis: a.nis,
                changed,
            })
        })
        .collect();
    let skipped = built
        .plan
        .skipped
        .into_iter()
        .filter_map(|s| {
            let c = by_id.get(&s.application_id)?;
            Some(NisSkippedDto {
                application_id: s.application_id,
                applicant_name: c.full_name.clone(),
                registration_number: c.registration_number.clone(),
                refusal: s.refusal,
            })
        })
        .collect();
    Ok(NisPreviewDto {
        academic_year_id,
        academic_year_name: built.year.name,
        locked: built.locked,
        changes: built.plan.changes,
        created: built.plan.created,
        rows,
        skipped,
    })
}
