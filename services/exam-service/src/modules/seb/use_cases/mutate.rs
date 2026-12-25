use platform_core::error::AppError;
use platform_core::storage::delete_or_log;
use serde_json::json;
use uuid::Uuid;

use crate::modules::seb::domain::{SebConfigRecord, UpdateSebConfigRequest, validate_seb_name};
use crate::modules::seb::repo::{self, SebConfigPatch};
use crate::modules::seb::use_cases::audit_seb_mutation;
use crate::state::ExamState;

pub(crate) async fn update(
    state: &ExamState,
    actor_id: Uuid,
    id: Uuid,
    request: UpdateSebConfigRequest,
) -> Result<SebConfigRecord, AppError> {
    let name = request.name.as_deref().map(validate_seb_name).transpose()?;
    let patch = SebConfigPatch {
        name,
        is_active: request.is_active,
    };
    let updated = repo::update(&state.pool, id, &patch)
        .await?
        .ok_or_else(|| AppError::not_found("SEB_CONFIG_NOT_FOUND"))?;
    audit_seb_mutation(
        state,
        actor_id,
        "exam-settings.update-seb-config",
        updated.id,
        json!({ "name": updated.name, "isActive": updated.is_active }),
    )
    .await;
    Ok(updated)
}

pub(crate) async fn delete(state: &ExamState, actor_id: Uuid, id: Uuid) -> Result<(), AppError> {
    let deleted = repo::delete(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("SEB_CONFIG_NOT_FOUND"))?;
    delete_or_log(
        state.storage.as_ref(),
        &deleted.storage_key,
        "removed SEB configuration",
    )
    .await;
    audit_seb_mutation(
        state,
        actor_id,
        "exam-settings.delete-seb-config",
        deleted.id,
        json!({ "name": deleted.name, "configKey": deleted.config_key }),
    )
    .await;
    Ok(())
}
