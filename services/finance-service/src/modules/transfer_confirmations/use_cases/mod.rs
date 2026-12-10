pub(in crate::modules::transfer_confirmations) mod approve;
pub(in crate::modules::transfer_confirmations) mod create_me;
pub(in crate::modules::transfer_confirmations) mod download_proof;
pub(in crate::modules::transfer_confirmations) mod list;
pub(in crate::modules::transfer_confirmations) mod list_bank_accounts;
pub(in crate::modules::transfer_confirmations) mod reject;

use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use serde_json::Value;
use uuid::Uuid;

use crate::state::FinanceState;

pub(super) async fn write_confirmation_audit(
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
            resource: "finance-transfer-confirmations".to_owned(),
            resource_id: Some(resource_id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
