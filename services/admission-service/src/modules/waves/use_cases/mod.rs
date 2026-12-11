pub(super) mod active;
pub(super) mod create;
pub(super) mod delete;
pub(super) mod get;
pub(super) mod list;
pub(super) mod update;

use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::waves::dto::AcademicYearRefDto;
use crate::state::AdmissionState;

pub(super) async fn academic_year_map(
    state: &AdmissionState,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, AcademicYearRefDto>, AppError> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = state.reference_lookup.list_academic_years(ids).await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            (
                row.id,
                AcademicYearRefDto {
                    id: row.id,
                    name: row.name,
                },
            )
        })
        .collect())
}
