use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::signers::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    actor_user_id: &str,
    id: Uuid,
) -> Result<(), AppError> {
    let (name, title) = repo::soft_delete(&state.pool, id).await?;
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: "correspondence-signers.delete".to_owned(),
            resource: "correspondence_signer".to_owned(),
            resource_id: Some(id.to_string()),
            metadata: Some(json!({
                "name": name,
                "title": title,
            })),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
    Ok(())
}
