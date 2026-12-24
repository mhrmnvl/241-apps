use platform_core::error::AppError;

use crate::modules::applicant::domain::dto::AdmissionGradeDto;
use crate::state::AdmissionState;

pub(crate) async fn execute(state: &AdmissionState) -> Result<Vec<AdmissionGradeDto>, AppError> {
    let grades = state.reference_lookup.active_grades().await?;
    Ok(grades
        .into_iter()
        .map(|g| AdmissionGradeDto {
            id: g.id,
            level: g.level,
            name: g.name,
        })
        .collect())
}
