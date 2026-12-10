use serde_json::json;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::seb::domain::{SebConfigRecord, UpdateSebConfigRequest, validate_seb_name};
use crate::modules::seb::repo::{self, SebConfigPatch};
use crate::modules::seb::use_cases::{audit_seb_mutation, delete_storage_best_effort};
use crate::state::ExamState;

pub(crate) async fn update(
    state: &ExamState,
    actor_id: Uuid,
    id: Uuid,
    request: UpdateSebConfigRequest,
) -> Result<SebConfigRecord, ExamError> {
    let name = request.name.as_deref().map(validate_seb_name).transpose()?;
    let patch = SebConfigPatch {
        name,
        active: request.active,
    };
    let updated = repo::update(&state.pool, id, &patch)
        .await?
        .ok_or_else(|| ExamError::not_found("Konfigurasi SEB tidak ditemukan"))?;
    audit_seb_mutation(
        state,
        actor_id,
        "exam.seb_config.update",
        updated.id,
        json!({ "name": updated.name, "active": updated.active }),
    )
    .await;
    Ok(updated)
}

pub(crate) async fn delete(state: &ExamState, actor_id: Uuid, id: Uuid) -> Result<(), ExamError> {
    let deleted = repo::delete(&state.pool, id)
        .await?
        .ok_or_else(|| ExamError::not_found("Konfigurasi SEB tidak ditemukan"))?;
    delete_storage_best_effort(state, &deleted.storage_key, "seb_config_delete").await;
    audit_seb_mutation(
        state,
        actor_id,
        "exam.seb_config.delete",
        deleted.id,
        json!({ "name": deleted.name, "configKey": deleted.config_key }),
    )
    .await;
    Ok(())
}
