pub(in crate::modules::savings) mod deposit;
pub(in crate::modules::savings) mod list_accounts;
pub(in crate::modules::savings) mod list_transactions;
pub(super) mod refs;
pub(in crate::modules::savings) mod void;
pub(in crate::modules::savings) mod withdraw;

use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use serde_json::Value;
use uuid::Uuid;

use crate::state::FinanceState;

pub(super) async fn write_savings_audit(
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
            resource: "finance-savings".to_owned(),
            resource_id: Some(resource_id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
