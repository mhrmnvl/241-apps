use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::graduations::domain::GraduationHoldDto;
use crate::modules::graduations::repo::queries;
use crate::modules::graduations::use_cases::unique_ids;
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    academic_year_id: Option<Uuid>,
) -> Result<Vec<GraduationHoldDto>, AppError> {
    let rows = queries::list_holds(&state.pool, academic_year_id).await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }

    let user_ids = unique_ids(rows.iter().map(|row| row.student_user_id));
    let year_ids = unique_ids(rows.iter().map(|row| row.academic_year_id));
    let (profiles, years) = tokio::try_join!(
        state.profile_lookup.find_by_user_ids(&user_ids),
        state.academic_lookup.list_academic_years(&year_ids),
    )?;

    let year_names: HashMap<Uuid, String> =
        years.into_iter().map(|year| (year.id, year.name)).collect();

    Ok(rows
        .into_iter()
        .map(|row| {
            let student_name = profiles
                .get(&row.student_user_id)
                .map_or_else(|| "-".to_owned(), |profile| profile.name.clone());
            GraduationHoldDto {
                id: row.id,
                student_id: row.student_id,
                student_name,
                nis: row.student_nis,
                academic_year_id: row.academic_year_id,
                academic_year_name: year_names
                    .get(&row.academic_year_id)
                    .cloned()
                    .unwrap_or_default(),
                reason: row.reason,
                decided_at: row.decided_at.to_jiff(),
            }
        })
        .collect())
}
