use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::enrich_one_run;
use crate::modules::payroll::audit::{ACTION_RUN_SUBMIT, record_payroll_audit};
use crate::modules::payroll::runs::http::dto::PayrollRunDto;
use crate::modules::payroll::runs::repo;
use crate::state::HrState;

pub(crate) async fn execute(
    state: &HrState,
    run_id: Uuid,
    actor_id: Uuid,
) -> Result<PayrollRunDto, AppError> {
    let record = repo::transition_to_submitted(&state.pool, run_id, actor_id).await?;
    let dto = enrich_one_run(state, record).await?;
    let actor_str = actor_id.to_string();
    let run_id_str = run_id.to_string();
    record_payroll_audit(
        state.audit_log.as_ref(),
        ACTION_RUN_SUBMIT,
        Some(&actor_str),
        Some(&run_id_str),
        json!({ "net": dto.totals.net }),
    )
    .await;
    Ok(dto)
}
