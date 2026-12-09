pub(crate) mod create_letter;
pub(crate) mod delete_letter;
pub(crate) mod download_archive;
pub(crate) mod download_snapshot_asset;
pub(crate) mod duplicate_letter;
pub(crate) mod get_letter;
pub(crate) mod issue_letter;
pub(crate) mod list_letters;
pub(crate) mod reserve_letter;
pub(crate) mod update_letter;
pub(crate) mod upload_archive;
pub(crate) mod void_letter;

use platform_core::access_control::assert_permissions;
use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::Value;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::outgoing::domain::OutgoingLetterMode;
use crate::modules::outgoing::repo;
use crate::modules::signers::domain::CorrespondenceSigner;
use crate::state::CorrespondenceState;

pub(super) const SIGN_DIGITAL_PERMISSION: &str = "correspondence-letters.sign-digital";
const OUTGOING_RESOURCE: &str = "outgoing_letter";

pub(super) fn assert_sign_digital(user: &AuthenticatedUser) -> Result<(), AppError> {
    assert_permissions(user, &[SIGN_DIGITAL_PERMISSION])
}

pub(super) fn has_sign_digital(user: &AuthenticatedUser) -> bool {
    assert_sign_digital(user).is_ok()
}

pub(super) async fn resolve_signer_for_issuance(
    tx: &mut Transaction<'_, Postgres>,
    mode: OutgoingLetterMode,
    signer_id: Option<Uuid>,
) -> Result<Option<CorrespondenceSigner>, AppError> {
    if mode == OutgoingLetterMode::Composed {
        let id = signer_id.ok_or_else(|| {
            AppError::bad_request_code(
                "SIGNER_REQUIRED",
                "Penandatangan aktif wajib dipilih sebelum menerbitkan surat",
            )
        })?;
        let signer = repo::find_active_signer_in_tx(tx, id)
            .await?
            .ok_or_else(|| {
                AppError::bad_request_code(
                    "SIGNER_REQUIRED",
                    "Penandatangan aktif wajib dipilih sebelum menerbitkan surat",
                )
            })?;
        return Ok(Some(signer));
    }
    match signer_id {
        Some(id) => {
            let signer = repo::find_signer_in_tx(tx, id)
                .await?
                .ok_or_else(|| AppError::not_found("Penandatangan tidak ditemukan"))?;
            Ok(signer.is_active.then_some(signer))
        }
        None => Ok(None),
    }
}

pub(super) async fn write_outgoing_audit(
    state: &CorrespondenceState,
    actor_user_id: &str,
    action: &str,
    resource_id: Uuid,
    metadata: Value,
) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: action.to_owned(),
            resource: OUTGOING_RESOURCE.to_owned(),
            resource_id: Some(resource_id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
