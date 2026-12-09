use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::signers::domain::CorrespondenceSigner;
use crate::modules::signers::repo;
use crate::shared::upload::validate_image_upload;
use crate::state::CorrespondenceState;

async fn delete_best_effort(state: &CorrespondenceState, key: &str, reason: &str) {
    if let Err(err) = state.storage.delete(key).await {
        tracing::warn!(key = %key, error = %err, "{reason}");
    }
}

async fn prune_old_signature_if_unreferenced(
    state: &CorrespondenceState,
    old_key: Option<String>,
    new_key: &str,
) {
    let Some(prev_key) = old_key.filter(|key| key != new_key) else {
        return;
    };
    match repo::is_signature_referenced_by_snapshot(&state.pool, &prev_key).await {
        Ok(false) => {
            delete_best_effort(state, &prev_key, "failed to delete replaced signature").await;
        }
        Ok(true) => {}
        Err(err) => {
            tracing::warn!(key = %prev_key, error = %err, "failed to verify signature retention");
        }
    }
}

pub(crate) async fn execute(
    state: &CorrespondenceState,
    actor_user_id: &str,
    id: Uuid,
    file_name: &str,
    bytes: Vec<u8>,
) -> Result<CorrespondenceSigner, AppError> {
    let validated = validate_image_upload(file_name, bytes)?;
    let _ = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Penandatangan tidak ditemukan"))?;
    let new_key = format!(
        "correspondence/signatures/{id}-{}.{}",
        Uuid::new_v4(),
        validated.extension
    );
    let size_bytes = validated.bytes.len();
    state
        .storage
        .put(&new_key, validated.bytes, validated.mime_type)
        .await?;
    let (updated, previous_key) = match repo::set_signature_key(&state.pool, id, &new_key).await {
        Ok(result) => result,
        Err(err) => {
            delete_best_effort(state, &new_key, "failed to rollback signer signature").await;
            return Err(err);
        }
    };
    prune_old_signature_if_unreferenced(state, previous_key, &new_key).await;
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: "correspondence-signers.signature-upload".to_owned(),
            resource: "correspondence_signer".to_owned(),
            resource_id: Some(updated.id.to_string()),
            metadata: Some(json!({
                "storageKey": new_key,
                "mimeType": validated.mime_type,
                "sizeBytes": size_bytes,
            })),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
    Ok(updated)
}
