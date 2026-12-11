use platform_core::audit_log::{AuditLogClient, AuditLogEntry, safe_write_audit};
use serde_json::Value;

pub async fn record_audit(
    client: &dyn AuditLogClient,
    actor_id: Option<&str>,
    action: &str,
    resource: &str,
    resource_id: Option<&str>,
    metadata: Option<Value>,
) {
    safe_write_audit(
        client,
        AuditLogEntry {
            user_id: actor_id.map(str::to_owned),
            action: action.to_owned(),
            resource: resource.to_owned(),
            resource_id: resource_id.map(str::to_owned),
            metadata,
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
