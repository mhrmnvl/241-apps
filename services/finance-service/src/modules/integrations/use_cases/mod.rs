pub(in crate::modules::integrations) mod list_admissions;
pub(in crate::modules::integrations) mod list_payroll;
pub(in crate::modules::integrations) mod post_admissions;
pub(in crate::modules::integrations) mod post_payroll;
mod post_payroll_tx;

use platform_core::audit_log::audit;
use platform_core::error::AppError;
use serde_json::Value;
use uuid::Uuid;

use crate::state::FinanceState;

pub(super) fn map_duplicate_source_ref(err: AppError, already_imported: AppError) -> AppError {
    if matches!(
        err,
        AppError::Conflict(ref refusal) if refusal.code == "DUPLICATE_SOURCE_REF"
    ) {
        return already_imported;
    }
    err
}

pub(super) async fn write_integration_audit(
    state: &FinanceState,
    actor_id: Uuid,
    resource_id: Option<Uuid>,
    metadata: Value,
) {
    audit(
        state.audit_log.as_ref(),
        Some(actor_id.to_string()),
        "finance-integrations.post",
        resource_id.map(|id| id.to_string()),
        Some(metadata),
    )
    .await;
}
