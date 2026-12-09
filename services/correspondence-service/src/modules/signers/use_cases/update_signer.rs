use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::signers::domain::{CorrespondenceSigner, UpdateSignerInput};
use crate::modules::signers::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    actor_user_id: &str,
    id: Uuid,
    input: UpdateSignerInput,
) -> Result<CorrespondenceSigner, AppError> {
    let validated = input.validate()?;
    let updated = repo::update(&state.pool, id, &validated).await?;
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: "correspondence-signers.update".to_owned(),
            resource: "correspondence_signer".to_owned(),
            resource_id: Some(updated.id.to_string()),
            metadata: Some(json!({
                "name": updated.name,
                "title": updated.title,
                "isDefault": updated.is_default,
                "isActive": updated.is_active,
            })),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
    Ok(updated)
}
