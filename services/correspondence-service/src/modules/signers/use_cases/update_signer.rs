use platform_core::audit_log::audit;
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
    audit(
        state.audit_log.as_ref(),
        Some(actor_user_id.to_owned()),
        "correspondence-signers.update",
        Some(updated.id.to_string()),
        Some(json!({
            "name": updated.name,
            "title": updated.title,
            "isDefault": updated.is_default,
            "isActive": updated.is_active,
        })),
    )
    .await;
    Ok(updated)
}
