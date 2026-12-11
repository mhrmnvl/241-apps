use platform_core::error::AppError;
use uuid::Uuid;

use super::academic_year_map;
use crate::modules::document_types::{DocumentTypeSummaryDto, list_active_document_types};
use crate::modules::waves::dto::{ActiveWaveDto, ActiveWavesResponseDto};
use crate::modules::waves::repo;
use crate::shared::time::{admission_today, date_to_utc_midnight};
use crate::state::AdmissionState;

pub(in crate::modules::waves) async fn execute(
    state: &AdmissionState,
) -> Result<ActiveWavesResponseDto, AppError> {
    let today = admission_today(&state.tz);
    let (waves, doc_types) = tokio::try_join!(
        repo::reader::find_active_open_waves(&state.pool, today),
        list_active_document_types(&state.pool)
    )?;

    let wave_ids: Vec<Uuid> = waves.iter().map(|w| w.id).collect();
    let ay_ids: Vec<Uuid> = waves.iter().map(|w| w.academic_year_id).collect();
    let (filled_map, ay_map) = tokio::try_join!(
        repo::count_filled_by_wave(&state.pool, &wave_ids),
        academic_year_map(state, &ay_ids)
    )?;

    let wave_dtos = waves
        .into_iter()
        .map(|wave| {
            let filled = filled_map.get(&wave.id).copied().unwrap_or(0);
            let remaining_quota = (i64::from(wave.quota) - filled).max(0);
            let academic_year = ay_map.get(&wave.academic_year_id).map(|y| y.name.clone());
            ActiveWaveDto {
                id: wave.id,
                name: wave.name,
                code: wave.code,
                academic_year,
                start_date: date_to_utc_midnight(wave.start_date),
                end_date: date_to_utc_midnight(wave.end_date),
                quota: wave.quota,
                remaining_quota,
                registration_fee: wave.registration_fee,
                description: wave.description,
            }
        })
        .collect();

    Ok(ActiveWavesResponseDto {
        waves: wave_dtos,
        document_types: doc_types
            .into_iter()
            .map(DocumentTypeSummaryDto::from)
            .collect(),
    })
}
