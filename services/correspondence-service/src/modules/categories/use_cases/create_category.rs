use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::json;

use crate::modules::categories::domain::{CreateCategoryInput, LetterCategory};
use crate::modules::categories::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    actor_user_id: &str,
    input: CreateCategoryInput,
) -> Result<LetterCategory, AppError> {
    let validated = input.validate()?;
    let created = repo::create(&state.pool, &validated).await?;
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: "correspondence-categories.create".to_owned(),
            resource: "letter_category".to_owned(),
            resource_id: Some(created.id.to_string()),
            metadata: Some(json!({
                "name": created.name,
                "code": created.code,
                "defaultLayout": created.default_layout,
            })),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
    Ok(created)
}
