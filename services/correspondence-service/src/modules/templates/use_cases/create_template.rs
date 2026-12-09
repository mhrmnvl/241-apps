use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::categories;
use crate::modules::templates::domain::{CreateTemplateInput, LetterTemplate};
use crate::modules::templates::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    actor_user_id: &str,
    actor_id: Uuid,
    input: CreateTemplateInput,
) -> Result<LetterTemplate, AppError> {
    categories::find_category_by_id(&state.pool, input.category_id)
        .await?
        .ok_or_else(|| AppError::not_found("Kategori surat tidak ditemukan"))?;
    let validated = input.validate()?;
    let created = repo::create(&state.pool, actor_id, &validated).await?;
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: "correspondence-templates.create".to_owned(),
            resource: "letter_template".to_owned(),
            resource_id: Some(created.id.to_string()),
            metadata: Some(json!({
                "name": created.name,
                "categoryId": created.category_id,
                "layoutType": created.layout_type,
            })),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
    Ok(created)
}
