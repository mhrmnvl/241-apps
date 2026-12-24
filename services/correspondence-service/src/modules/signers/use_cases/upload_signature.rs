use platform_core::audit_log::audit;
use platform_core::error::AppError;
use platform_core::storage::delete_or_log;
use serde_json::json;
use uuid::Uuid;

use crate::modules::signers::domain::CorrespondenceSigner;
use crate::modules::signers::repo;
use crate::shared::upload::validate_image_upload;
use crate::state::CorrespondenceState;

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
            delete_or_log(state.storage.as_ref(), &prev_key, "replaced signature").await;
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
        .ok_or_else(|| AppError::not_found("SIGNER_NOT_FOUND"))?;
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
            delete_or_log(state.storage.as_ref(), &new_key, "unsaved signer signature").await;
            return Err(err);
        }
    };
    prune_old_signature_if_unreferenced(state, previous_key, &new_key).await;
    audit(
        state.audit_log.as_ref(),
        Some(actor_user_id.to_owned()),
        "correspondence-signers.upload-signature",
        Some(updated.id.to_string()),
        Some(json!({
            "storageKey": new_key,
            "mimeType": validated.mime_type,
            "sizeBytes": size_bytes,
        })),
    )
    .await;
    Ok(updated)
}
