use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::storage::upload_guard::file_too_large;
use serde_json::json;
use uuid::Uuid;

use crate::modules::incoming::domain::{IncomingFileMeta, IncomingLetter};
use crate::modules::incoming::repo;
use crate::modules::incoming::use_cases::write_incoming_audit;
use crate::shared::upload::{MAX_UPLOAD_BYTES, validate_archive_upload};
use crate::state::CorrespondenceState;

async fn delete_best_effort(state: &CorrespondenceState, key: &str, reason: &str) {
    if let Err(err) = state.storage.delete(key).await {
        tracing::warn!(key = %key, error = %err, "{reason}");
    }
}

fn clamp_original_name(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "incoming-letter".to_owned();
    }
    trimmed.chars().take(255).collect()
}

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    id: Uuid,
    file_name: &str,
    bytes: Vec<u8>,
) -> Result<IncomingLetter, AppError> {
    let actor_id = user.user_uuid()?;
    let validated = validate_archive_upload(file_name, bytes)?;
    let size_bytes =
        i32::try_from(validated.bytes.len()).map_err(|_| file_too_large(MAX_UPLOAD_BYTES))?;
    if !repo::exists_active(&state.pool, id).await? {
        return Err(AppError::not_found("INCOMING_LETTER_NOT_FOUND"));
    }
    let new_key = format!(
        "correspondence/incoming/{}.{}",
        Uuid::new_v4(),
        validated.extension
    );
    let meta = IncomingFileMeta {
        storage_key: new_key.clone(),
        original_name: clamp_original_name(file_name),
        mime_type: validated.mime_type.to_owned(),
        size_bytes,
    };
    state
        .storage
        .put(&new_key, validated.bytes, validated.mime_type)
        .await?;
    let (updated, previous_key) =
        match repo::set_incoming_file(&state.pool, id, actor_id, &meta).await {
            Ok(result) => result,
            Err(err) => {
                delete_best_effort(state, &new_key, "failed to rollback incoming file").await;
                return Err(err);
            }
        };
    if let Some(old_key) = previous_key.filter(|key| key != &new_key) {
        delete_best_effort(state, &old_key, "failed to delete replaced incoming file").await;
    }
    write_incoming_audit(
        state,
        &user.user_id,
        "correspondence-incoming.file-upload",
        updated.id,
        json!({
            "storageKey": meta.storage_key,
            "originalName": meta.original_name,
            "mimeType": meta.mime_type,
            "sizeBytes": meta.size_bytes,
        }),
    )
    .await;
    Ok(updated)
}
