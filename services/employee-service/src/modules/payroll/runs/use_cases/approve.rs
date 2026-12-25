use axum::extract::OriginalUri;
use axum::http::Method;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::enrich_one_run;
use crate::modules::payroll::audit::{
    ACTION_RUN_APPROVE, record_payroll_audit, record_payroll_denied,
};
use crate::modules::payroll::runs::http::dto::PayrollRunDto;
use crate::modules::payroll::runs::repo;
use crate::state::EmployeeState;

pub(crate) async fn execute(
    state: &EmployeeState,
    run_id: Uuid,
    actor_id: Uuid,
    uri: &OriginalUri,
    method: &Method,
) -> Result<PayrollRunDto, AppError> {
    let actor_str = actor_id.to_string();
    let run_id_str = run_id.to_string();
    let record = match repo::transition_to_approved(&state.pool, run_id, actor_id).await {
        Ok(rec) => rec,
        Err(err @ AppError::Forbidden { .. }) => {
            record_payroll_denied(
                state.audit_log.as_ref(),
                Some(&actor_str),
                Some(&run_id_str),
                uri,
                method,
            )
            .await;
            return Err(err);
        }
        Err(err) => return Err(err),
    };
    record_payroll_audit(
        state.audit_log.as_ref(),
        ACTION_RUN_APPROVE,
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
