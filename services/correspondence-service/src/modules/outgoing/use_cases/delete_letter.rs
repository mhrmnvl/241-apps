use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::outgoing::domain::OutgoingLetterStatus;
use crate::modules::outgoing::repo;
use crate::modules::outgoing::use_cases::write_outgoing_audit;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<(), AppError> {
    let actor_id = user.user_uuid()?;
    let mut tx = state.pool.begin().await?;
    let existing = repo::lock_by_id_for_update(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Surat keluar tidak ditemukan"))?;
    if existing.status != OutgoingLetterStatus::Draft {
        return Err(AppError::conflict(
            "LETTER_STATUS_INVALID",
            "Hanya surat berstatus DRAFT yang dapat dihapus",
        ));
    }
    let subject = existing.subject;
    repo::soft_delete_locked_letter_in_tx(&mut tx, id, actor_id).await?;
    tx.commit().await?;
    write_outgoing_audit(
        state,
        &user.user_id,
        "correspondence-letters.delete",
        id,
        json!({ "subject": subject }),
    )
    .await;
    Ok(())
}
