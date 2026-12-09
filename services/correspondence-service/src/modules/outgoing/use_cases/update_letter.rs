use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::outgoing::domain::{OutgoingLetter, UpdateOutgoingLetterInput};
use crate::modules::outgoing::repo;
use crate::modules::outgoing::use_cases::{assert_sign_digital, write_outgoing_audit};
use crate::state::CorrespondenceState;

fn enforce_digital_patch_guard(
    user: &AuthenticatedUser,
    existing: &OutgoingLetter,
    input: &UpdateOutgoingLetterInput,
) -> Result<(), AppError> {
    let touches_digital =
        input.use_digital_signature.is_some() || input.use_digital_stamp.is_some();
    let next_sig = input
        .use_digital_signature
        .unwrap_or(existing.use_digital_signature);
    let next_stamp = input
        .use_digital_stamp
        .unwrap_or(existing.use_digital_stamp);
    if touches_digital && (next_sig || next_stamp) {
        assert_sign_digital(user)?;
    }
    Ok(())
}

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    id: Uuid,
    input: UpdateOutgoingLetterInput,
) -> Result<OutgoingLetter, AppError> {
    let actor_id = user.user_uuid()?;
    let mut tx = state.pool.begin().await?;
    let existing = repo::lock_by_id_for_update(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Surat keluar tidak ditemukan"))?;
    enforce_digital_patch_guard(user, &existing, &input)?;
    let valid = input.validate(&existing)?;
    if let Some(category_id) = valid.category_id
        && category_id != existing.category_id
    {
        let _ = repo::find_category_for_share(&mut tx, category_id).await?;
    }
    if let Some(&template_id) = valid.template_id.value() {
        repo::ensure_template_exists_in_tx(&mut tx, template_id).await?;
    }
    if let Some(&signer_id) = valid.signer_id.value() {
        let _ = repo::find_signer_in_tx(&mut tx, signer_id)
            .await?
            .ok_or_else(|| AppError::not_found("Penandatangan tidak ditemukan"))?;
    }
    let updated = repo::update_letter_in_tx(&mut tx, id, actor_id, &valid).await?;
    tx.commit().await?;
    write_outgoing_audit(
        state,
        &user.user_id,
        "correspondence-letters.update",
        updated.id,
        json!({
            "categoryId": updated.category_id,
            "mode": updated.mode,
            "status": updated.status,
        }),
    )
    .await;
    Ok(updated)
}
