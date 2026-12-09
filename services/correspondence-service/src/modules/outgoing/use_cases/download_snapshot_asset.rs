use platform_core::error::AppError;
use platform_core::storage::StoredObject;
use uuid::Uuid;

use crate::modules::outgoing::domain::{OutgoingLetter, OutgoingLetterStatus, SnapshotAssetSlot};
use crate::modules::outgoing::repo;
use crate::modules::{settings, signers};
use crate::state::CorrespondenceState;

fn resolve_frozen_key(letter: &OutgoingLetter, slot: SnapshotAssetSlot) -> Option<String> {
    match slot {
        SnapshotAssetSlot::Logo | SnapshotAssetSlot::Stamp | SnapshotAssetSlot::Basmalah => letter
            .letterhead_snapshot
            .as_ref()
            .and_then(|snap| snap.storage_key(slot))
            .map(str::to_owned),
        SnapshotAssetSlot::Signature => letter
            .signer_snapshot
            .as_ref()
            .and_then(|snap| snap.signature_storage_key.clone()),
    }
}

async fn resolve_live_key(
    state: &CorrespondenceState,
    letter: &OutgoingLetter,
    slot: SnapshotAssetSlot,
) -> Result<Option<String>, AppError> {
    if let Some(setting_slot) = slot.as_setting_slot() {
        let setting = settings::get_or_bootstrap_setting(state).await?;
        return Ok(setting.storage_key(setting_slot).map(str::to_owned));
    }
    let Some(signer_id) = letter.signer_id else {
        return Ok(None);
    };
    let signer = signers::find_signer_by_id(&state.pool, signer_id).await?;
    Ok(signer.and_then(|row| row.signature_storage_key))
}

pub(crate) async fn execute(
    state: &CorrespondenceState,
    id: Uuid,
    slot: SnapshotAssetSlot,
) -> Result<StoredObject, AppError> {
    let letter = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Surat keluar tidak ditemukan"))?;
    let storage_key = match letter.status {
        OutgoingLetterStatus::Issued | OutgoingLetterStatus::Void => {
            resolve_frozen_key(&letter, slot)
        }
        OutgoingLetterStatus::Draft | OutgoingLetterStatus::Reserved => {
            resolve_live_key(state, &letter, slot).await?
        }
    }
    .ok_or_else(|| AppError::not_found("Aset surat tidak ditemukan"))?;
    state.storage.get(&storage_key).await
}
