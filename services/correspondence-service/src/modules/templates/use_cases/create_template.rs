use platform_core::audit_log::audit;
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
        .ok_or_else(|| AppError::not_found("LETTER_CATEGORY_NOT_FOUND"))?;
    let validated = input.validate()?;
    let created = repo::create(&state.pool, actor_id, &validated).await?;
    audit(
        state.audit_log.as_ref(),
        Some(actor_user_id.to_owned()),
        "correspondence-templates.create",
        Some(created.id.to_string()),
        Some(json!({
            "name": created.name,
            "categoryId": created.category_id,
            "layoutType": created.layout_type,
        })),
    )
    .await;
    Ok(created)
}
