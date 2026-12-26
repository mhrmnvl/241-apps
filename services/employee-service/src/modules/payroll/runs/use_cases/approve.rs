use serde_json::json;
use service_kit::error::AppError;
use uuid::Uuid;

use super::enrich_one_run;
use crate::modules::payroll::audit::record_payroll_audit;
use crate::modules::payroll::runs::dto::PayrollRunDto;
use crate::modules::payroll::runs::repo;
use crate::state::EmployeeState;

pub(crate) async fn execute(
    state: &EmployeeState,
    run_id: Uuid,
    actor_id: Uuid,
) -> Result<PayrollRunDto, AppError> {
    let actor_str = actor_id.to_string();
    let run_id_str = run_id.to_string();
    let record = repo::transition_to_approved(&state.pool, run_id, actor_id).await?;
    record_payroll_audit(
        state.audit_log.as_ref(),
        "payroll-runs.approve",
        Some(&actor_str),
        Some(&run_id_str),
        json!({
            "net": record.totals.net,
            "employees": record.totals.employee_count,
        }),
    )
    .await;
    enrich_one_run(state, record).await
}
