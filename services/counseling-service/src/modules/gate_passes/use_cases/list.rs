use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use uuid::Uuid;

use crate::modules::gate_passes::repo::{self, ListGatePassesFilter};
use crate::modules::gate_passes::use_cases::{GatePassDto, map_gate_pass_dto, resolve_user_names};
use crate::state::CounselingState;

pub(crate) struct PagedGatePasses {
    pub items: Vec<GatePassDto>,
    pub total: i64,
}

pub(crate) async fn execute(
    state: &CounselingState,
    filter: &ListGatePassesFilter,
    page: NormalizedPagination,
) -> Result<PagedGatePasses, AppError> {
    let (records, total) = repo::queries::list_paged(&state.pool, filter, page).await?;
    let user_ids: Vec<Uuid> = records.iter().map(|r| r.approved_by_user_id).collect();
    let names = resolve_user_names(state, &user_ids).await?;
    let items = records
        .into_iter()
        .map(|record| map_gate_pass_dto(record, &names))
        .collect();
    Ok(PagedGatePasses { items, total })
}
