use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::outgoing::domain::{
    OutgoingLetter, OutgoingLetterStatus, VoidOutgoingLetterInput, validate_void_reason,
};
use crate::modules::outgoing::repo;
use crate::modules::outgoing::use_cases::write_outgoing_audit;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    id: Uuid,
    input: VoidOutgoingLetterInput,
) -> Result<OutgoingLetter, AppError> {
    let actor_id = user.user_uuid()?;
    let reason = validate_void_reason(&input.void_reason)?;
    let mut tx = state.pool.begin().await?;
    let existing = repo::lock_by_id_for_update(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Surat keluar tidak ditemukan"))?;
    if !matches!(
        existing.status,
        OutgoingLetterStatus::Reserved | OutgoingLetterStatus::Issued
    ) {
        return Err(AppError::conflict(
            "LETTER_STATUS_INVALID",
            "Hanya surat berstatus RESERVED atau ISSUED yang dapat dibatalkan",
        ));
    }
    let previous_status = existing.status;
    let voided = repo::void_locked_letter_in_tx(&mut tx, id, actor_id, &reason).await?;
    tx.commit().await?;
    write_outgoing_audit(
        state,
        &user.user_id,
        "correspondence-letters.void",
        voided.id,
        json!({
            "previousStatus": previous_status,
            "letterNumber": voided.letter_number,
            "voidReason": reason,
        }),
    )
    .await;
    Ok(voided)
}
