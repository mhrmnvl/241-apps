use platform_core::audit_log::audit;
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
    audit(
        state.audit_log.as_ref(),
        Some(actor_user_id.to_owned()),
        "correspondence-templates.update",
        Some(updated.id.to_string()),
        Some(json!({
            "name": updated.name,
            "categoryId": updated.category_id,
            "layoutType": updated.layout_type,
            "isActive": updated.is_active,
        })),
    )
    .await;
    Ok(updated)
}
