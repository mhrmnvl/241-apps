pub(in crate::modules::payments) mod create;
pub(in crate::modules::payments) mod download_proof;
pub(in crate::modules::payments) mod get;
pub(in crate::modules::payments) mod list;
pub(in crate::modules::payments) mod receipt;
pub(in crate::modules::payments) mod upload_proof;
pub(in crate::modules::payments) mod void;

use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use serde_json::Value;
use uuid::Uuid;

use crate::state::FinanceState;

pub(super) async fn write_payment_audit(
    state: &FinanceState,
    actor_id: Uuid,
    action: &str,
    resource_id: Uuid,
    metadata: Value,
) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_id.to_string()),
            action: action.to_owned(),
            resource: "finance-payments".to_owned(),
            resource_id: Some(resource_id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
