use platform_core::error::AppError;
use uuid::Uuid;

use super::academic_year_map;
use crate::modules::waves::dto::WaveDto;
use crate::modules::waves::repo;
use crate::state::AdmissionState;

pub(in crate::modules::waves) async fn execute(
    state: &AdmissionState,
    id: Uuid,
) -> Result<WaveDto, AppError> {
    let (wave, app_count) = repo::reader::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Gelombang pendaftaran tidak ditemukan"))?;
    let ay_map = academic_year_map(state, &[wave.academic_year_id]).await?;
    let academic_year = ay_map.get(&wave.academic_year_id).cloned();
    Ok(WaveDto::from_row(wave, academic_year, Some(app_count)))
}
