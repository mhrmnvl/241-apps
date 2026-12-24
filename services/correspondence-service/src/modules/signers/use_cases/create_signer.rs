use platform_core::audit_log::audit;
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
    audit(
        state.audit_log.as_ref(),
        Some(actor_user_id.to_owned()),
        "correspondence-signers.create",
        Some(created.id.to_string()),
        Some(json!({
            "name": created.name,
            "title": created.title,
            "isDefault": created.is_default,
            "isActive": created.is_active,
        })),
    )
    .await;
    Ok(created)
}
