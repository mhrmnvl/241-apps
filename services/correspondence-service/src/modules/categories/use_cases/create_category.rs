use platform_core::audit_log::audit;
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
    audit(
        state.audit_log.as_ref(),
        Some(actor_user_id.to_owned()),
        "correspondence-categories.create",
        Some(created.id.to_string()),
        Some(json!({
            "name": created.name,
            "code": created.code,
            "defaultLayout": created.default_layout,
        })),
    )
    .await;
    Ok(created)
}
