pub(super) mod create;
pub(super) mod mutate;

use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::storage::StoredObject;
use serde_json::Value;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::seb::domain::verifier::{
    normalize_allowed_page_url, verify_proof_against_configs,
};
use crate::modules::seb::domain::{SebConfigRecord, SebProof, SebVerification};
use crate::modules::seb::repo;
use crate::state::ExamState;

pub(super) async fn delete_storage_best_effort(
    state: &ExamState,
    storage_key: &str,
    context: &str,
) {
    if let Err(err) = state.storage.delete(storage_key).await {
        tracing::error!(
            storage_key = %storage_key,
            context,
            error = %err,
            "failed to delete SEB S3 object"
        );
    }
}

pub(super) async fn audit_seb_mutation(
    state: &ExamState,
    actor_id: Uuid,
    action: &str,
    resource_id: Uuid,
    metadata: Value,
) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_id.to_string()),
            action: action.to_owned(),
            resource: "seb_config".to_owned(),
            resource_id: Some(resource_id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}

pub(super) async fn list(state: &ExamState) -> Result<Vec<SebConfigRecord>, ExamError> {
    repo::list(&state.pool).await
}

pub(super) async fn list_active(state: &ExamState) -> Result<Vec<SebConfigRecord>, ExamError> {
    repo::list_active(&state.pool).await
}

pub(super) async fn read_active_file(
    state: &ExamState,
    id: Uuid,
) -> Result<(SebConfigRecord, StoredObject), ExamError> {
    let config = repo::find_by_id(&state.pool, id)
        .await?
        .filter(|cfg| cfg.active)
        .ok_or_else(|| ExamError::not_found("Konfigurasi SEB tidak ditemukan"))?;
    let stored = state.storage.get(&config.storage_key).await?;
    Ok((config, stored))
}

pub async fn verify_seb_proof(
    state: &ExamState,
    proof: Option<&SebProof>,
) -> Result<SebVerification, ExamError> {
    let Some(proof) = proof else {
        return Ok(SebVerification::not_verified());
    };
    if normalize_allowed_page_url(&proof.page_url, &state.allowed_origins).is_none() {
        return Ok(SebVerification::not_verified());
    }
    let active_configs = repo::list_active(&state.pool).await?;
    Ok(verify_proof_against_configs(
        Some(proof),
        &state.allowed_origins,
        &active_configs,
    ))
}
