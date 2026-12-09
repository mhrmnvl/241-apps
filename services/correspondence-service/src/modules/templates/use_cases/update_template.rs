use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::templates::domain::{LetterTemplate, UpdateTemplateInput};
use crate::modules::templates::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    actor_user_id: &str,
    actor_id: Uuid,
    id: Uuid,
    input: UpdateTemplateInput,
) -> Result<LetterTemplate, AppError> {
    let updated = repo::update(&state.pool, id, actor_id, input).await?;
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: "correspondence-templates.update".to_owned(),
            resource: "letter_template".to_owned(),
            resource_id: Some(updated.id.to_string()),
            metadata: Some(json!({
                "name": updated.name,
                "categoryId": updated.category_id,
                "layoutType": updated.layout_type,
                "isActive": updated.is_active,
            })),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
    Ok(updated)
}
