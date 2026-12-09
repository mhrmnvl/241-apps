use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::cases::repo;
use crate::modules::cases::use_cases::dto::{CaseDetailDto, map_case_detail};
use crate::modules::cases::use_cases::resolve_user_names;
use crate::state::CounselingState;

pub(crate) async fn execute(state: &CounselingState, id: Uuid) -> Result<CaseDetailDto, AppError> {
    let record = repo::queries::find_by_id(&state.pool, id).await?;
    let linked = repo::queries::list_linked_incidents(&state.pool, id).await?;
    let ids: Vec<Uuid> = record.assigned_counselor_user_id.into_iter().collect();
    let names = resolve_user_names(state, &ids).await?;
    Ok(map_case_detail(record, linked, &names))
}
