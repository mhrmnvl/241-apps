pub(super) mod create;
pub(super) mod delete;
pub(super) mod get;
pub(super) mod list;
pub(super) mod update;

use platform_core::audit_log::{AuditLogClient, AuditLogEntry, safe_write_audit};
use serde_json::Value;
use uuid::Uuid;

pub(super) async fn write_ethics_audit(
    audit_log: &dyn AuditLogClient,
    actor_user_id: &str,
    action: &str,
    rule_id: Uuid,
    metadata: Option<Value>,
) {
    safe_write_audit(
        audit_log,
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: action.to_owned(),
            resource: "ethics_rule".to_owned(),
            resource_id: Some(rule_id.to_string()),
            metadata,
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
