use std::collections::BTreeMap;

use platform_core::error::AppError;

use crate::modules::applications::domain::dto::{AdmissionStatsDto, StatsQuery};
use crate::modules::applications::repo::queries::{get_stats_waves, get_status_counts};
use crate::state::AdmissionState;

pub(in crate::modules::applications) async fn execute(
    state: &AdmissionState,
    query: StatsQuery,
) -> Result<AdmissionStatsDto, AppError> {
    let (status_counts, waves) = tokio::try_join!(
        get_status_counts(&state.pool, query.wave_id, query.academic_year_id),
        get_stats_waves(&state.pool, query.wave_id, query.academic_year_id),
    )?;
    let mut total = 0_i64;
    let mut by_status = BTreeMap::new();
    for (status, count) in status_counts {
        total += count;
        by_status.insert(status, count);
    }
    Ok(AdmissionStatsDto {
        total,
        by_status,
        waves,
    })
}
