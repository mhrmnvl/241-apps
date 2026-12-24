use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::settings::domain::{CorrespondenceSetting, SettingAssetSlot};
use crate::modules::settings::repo;
use crate::modules::settings::use_cases::get_setting;
use crate::shared::upload::validate_image_upload;
use crate::state::CorrespondenceState;

async fn delete_best_effort(state: &CorrespondenceState, key: &str, reason: &str) {
    if let Err(err) = state.storage.delete(key).await {
        tracing::warn!(key = %key, error = %err, "{reason}");
    }
}

async fn prune_old_asset_if_unreferenced(
    state: &CorrespondenceState,
    slot: SettingAssetSlot,
    old_key: Option<String>,
    new_key: &str,
) {
    let Some(prev_key) = old_key.filter(|key| key != new_key) else {
        return;
    };
    let check =
        repo::is_asset_referenced_by_snapshot(&state.pool, slot.snapshot_key(), &prev_key).await;
    match check {
        Ok(false) => delete_best_effort(state, &prev_key, "failed to delete replaced asset").await,
        Ok(true) => {}
        Err(err) => {
            tracing::warn!(key = %prev_key, error = %err, "failed to verify asset retention");
        }
    }
}

pub(crate) async fn execute(
    state: &CorrespondenceState,
    actor_user_id: &str,
    actor_id: Uuid,
    slot: SettingAssetSlot,
    file_name: &str,
    bytes: Vec<u8>,
) -> Result<CorrespondenceSetting, AppError> {
    let validated = validate_image_upload(file_name, bytes)?;
    let _ = get_setting::execute(state).await?;
    let school = state.identity_lookup.required_school_profile().await?;
    let new_key = format!(
        "correspondence/assets/{}-{}.{}",
        slot.as_str(),
        Uuid::new_v4(),
        validated.extension
    );
    let size_bytes = validated.bytes.len();
    state
        .storage
        .put(&new_key, validated.bytes, validated.mime_type)
        .await?;
    let (updated, previous_key) =
        match repo::set_asset_key(&state.pool, slot, &new_key, actor_id).await {
            Ok((row, previous_key)) => (row.with_school(school), previous_key),
            Err(err) => {
                delete_best_effort(state, &new_key, "failed to rollback setting asset").await;
                return Err(err);
            }
        };
    prune_old_asset_if_unreferenced(state, slot, previous_key, &new_key).await;
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: "correspondence-settings.asset-upload".to_owned(),
            resource: "correspondence_setting".to_owned(),
            resource_id: Some(updated.id.to_string()),
            metadata: Some(json!({
                "slot": slot.as_str(),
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
