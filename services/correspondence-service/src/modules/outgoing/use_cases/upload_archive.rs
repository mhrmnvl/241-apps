use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::storage::upload_guard::file_too_large;
use serde_json::json;
use uuid::Uuid;

use crate::modules::outgoing::domain::{ArchiveFileMeta, OutgoingLetter, OutgoingLetterStatus};
use crate::modules::outgoing::repo;
use crate::modules::outgoing::use_cases::write_outgoing_audit;
use crate::shared::upload::{MAX_UPLOAD_BYTES, validate_archive_upload};
use crate::state::CorrespondenceState;

async fn delete_best_effort(state: &CorrespondenceState, key: &str, reason: &str) {
    if let Err(err) = state.storage.delete(key).await {
        tracing::warn!(key = %key, error = %err, "{reason}");
    }
}

async fn prune_old_archive(
    state: &CorrespondenceState,
    previous_key: Option<String>,
    new_key: &str,
) {
    let Some(old_key) = previous_key.filter(|key| key != new_key) else {
        return;
    };
    match repo::is_archive_key_referenced(&state.pool, &old_key).await {
        Ok(false) => {
            delete_best_effort(
                state,
                &old_key,
                "failed to delete replaced outgoing archive",
            )
            .await;
        }
        Ok(true) => {}
        Err(err) => {
            tracing::warn!(key = %old_key, error = %err, "failed to check archive retention");
        }
    }
}

fn clamp_original_name(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "archive".to_owned();
    }
    trimmed.chars().take(255).collect()
}

async fn ensure_archive_uploadable(state: &CorrespondenceState, id: Uuid) -> Result<(), AppError> {
    let existing = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("OUTGOING_LETTER_NOT_FOUND"))?;
    if existing.status == OutgoingLetterStatus::Voided {
        return Err(AppError::conflict("LETTER_CANCELLED"));
    }
    Ok(())
}

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    id: Uuid,
    file_name: &str,
    bytes: Vec<u8>,
) -> Result<OutgoingLetter, AppError> {
    let actor_id = user.user_uuid()?;
    let validated = validate_archive_upload(file_name, bytes)?;
    let size_bytes =
        i32::try_from(validated.bytes.len()).map_err(|_| file_too_large(MAX_UPLOAD_BYTES))?;
    ensure_archive_uploadable(state, id).await?;
    let new_key = format!(
        "correspondence/outgoing/{id}-{}.{}",
        Uuid::new_v4(),
        validated.extension
    );
    let meta = ArchiveFileMeta {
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
        match repo::set_archive_file(&state.pool, id, actor_id, &meta).await {
            Ok(result) => result,
            Err(err) => {
                delete_best_effort(state, &new_key, "failed to rollback outgoing archive").await;
                return Err(err);
            }
        };
    prune_old_archive(state, previous_key, &new_key).await;
    write_outgoing_audit(
        state,
        &user.user_id,
        "correspondence-letters.archive-upload",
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
