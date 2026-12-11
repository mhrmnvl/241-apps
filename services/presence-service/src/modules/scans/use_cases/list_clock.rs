use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;

use super::super::domain::ListScansFilter;
use super::super::http::dto::{ScanListItemDto, ScanQuery};
use super::super::repo;
use crate::shared::clock::ClockAnchor;
use crate::shared::date::parse_flexible_timestamp_bound;
use crate::state::PresenceState;

pub(crate) struct ScanListPage {
    pub items: Vec<ScanListItemDto>,
    pub total: i64,
}

pub(crate) fn get_clock(state: &PresenceState) -> ClockAnchor {
    ClockAnchor::new(state.clock.now())
}

pub(crate) async fn list_scans(
    state: &PresenceState,
    query: ScanQuery,
    page: NormalizedPagination,
) -> Result<ScanListPage, AppError> {
    let date_from = query
        .date_from
        .as_deref()
        .map(|raw| parse_flexible_timestamp_bound(raw, &state.tz, false))
        .transpose()?;
    let date_to = query
        .date_to
        .as_deref()
        .map(|raw| parse_flexible_timestamp_bound(raw, &state.tz, true))
        .transpose()?;
    let filter = ListScansFilter {
        device_id: query.device_id,
        credential_id: query.credential_id,
        outcome: query.outcome,
        date_from,
        date_to,
    };
    let (rows, total) = repo::list_paged(&state.pool, &filter, page).await?;
    let items = rows.into_iter().map(ScanListItemDto::from).collect();
    Ok(ScanListPage { items, total })
}
