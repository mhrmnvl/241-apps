pub(in crate::modules::bills) mod adjust;
pub(in crate::modules::bills) mod bulk_spp;
mod bulk_spp_targets;
pub(in crate::modules::bills) mod get;
pub(in crate::modules::bills) mod issuance;
mod issuance_setup;
mod issuance_waivers;
pub(in crate::modules::bills) mod issue;
mod issue_resolver;
pub(in crate::modules::bills) mod list;
pub(in crate::modules::bills) mod void;

use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use serde_json::Value;
use uuid::Uuid;

use crate::state::FinanceState;

pub(super) async fn write_bill_audit(
    state: &FinanceState,
    actor_id: Uuid,
    action: &str,
    resource_id: Option<Uuid>,
    metadata: Value,
) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_id.to_string()),
            action: action.to_owned(),
            resource: "finance-bills".to_owned(),
            resource_id: resource_id.map(|id| id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
