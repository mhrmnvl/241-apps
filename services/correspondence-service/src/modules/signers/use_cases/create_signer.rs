use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::json;

use crate::modules::signers::domain::{CorrespondenceSigner, CreateSignerInput};
use crate::modules::signers::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    actor_user_id: &str,
    input: CreateSignerInput,
) -> Result<CorrespondenceSigner, AppError> {
    let validated = input.validate()?;
    let created = repo::create(&state.pool, &validated).await?;
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: "correspondence-signers.create".to_owned(),
            resource: "correspondence_signer".to_owned(),
            resource_id: Some(created.id.to_string()),
            metadata: Some(json!({
                "name": created.name,
                "title": created.title,
                "isDefault": created.is_default,
                "isActive": created.is_active,
            })),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
    Ok(created)
}
