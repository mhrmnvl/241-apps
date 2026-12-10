pub(in crate::modules::integrations) mod list_admissions;
pub(in crate::modules::integrations) mod list_payroll;
pub(in crate::modules::integrations) mod post_admissions;
pub(in crate::modules::integrations) mod post_payroll;
mod post_payroll_tx;

use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::Value;
use uuid::Uuid;

use crate::state::FinanceState;

pub(super) fn map_duplicate_source_ref(
    err: AppError,
    already_imported_message: String,
) -> AppError {
    if matches!(
        err,
        AppError::Conflict {
            code: Some(ref code),
            ..
        } if code == "DUPLICATE_SOURCE_REF"
    ) {
        return AppError::conflict("ALREADY_IMPORTED", already_imported_message);
    }
    err
}

pub(super) async fn write_integration_audit(
    state: &FinanceState,
    actor_id: Uuid,
    resource_id: Option<Uuid>,
    metadata: Value,
) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_id.to_string()),
            action: "finance-integrations.post".to_owned(),
            resource: "finance-integrations".to_owned(),
            resource_id: resource_id.map(|id| id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
