pub(super) mod create;
pub(super) mod delete;
pub(super) mod get;
pub(super) mod list;
pub(super) mod update;

use platform_core::audit_log::{AuditLogClient, audit};
use serde_json::Value;
use uuid::Uuid;

pub(super) async fn write_ethics_audit(
    audit_log: &dyn AuditLogClient,
    actor_user_id: &str,
    action: &str,
    rule_id: Uuid,
    metadata: Option<Value>,
) {
    audit(
        audit_log,
        Some(actor_user_id.to_owned()),
        action,
        Some(rule_id.to_string()),
        metadata,
    )
    .await;
}
