use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::json;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::categories;
use crate::modules::categories::domain::LetterLayoutType;
use crate::modules::outgoing::domain::{
    LetterheadSnapshot, OutgoingLetter, OutgoingLetterMode, OutgoingLetterStatus, SignerSnapshot,
    require_valid_decree_sections,
};
use crate::modules::outgoing::number_policy::{format_letter_number, resolve_number_pattern};
use crate::modules::outgoing::repo::{self, IssueLetterDbPayload};
use crate::modules::outgoing::use_cases::{
    assert_sign_digital, resolve_signer_for_issuance, write_outgoing_audit,
};
use crate::modules::settings;
use crate::modules::settings::domain::CorrespondenceSetting;
use crate::state::CorrespondenceState;

fn validate_issue_preconditions(
    user: &AuthenticatedUser,
    letter: &OutgoingLetter,
) -> Result<(), AppError> {
    if !matches!(
        letter.status,
        OutgoingLetterStatus::Draft | OutgoingLetterStatus::Reserved
    ) {
        return Err(AppError::conflict(
            "LETTER_STATUS_INVALID",
            "Hanya surat berstatus DRAFT atau RESERVED yang dapat diterbitkan",
        ));
    }
    if letter.use_digital_signature || letter.use_digital_stamp {
        assert_sign_digital(user)?;
    }
    if letter.mode == OutgoingLetterMode::ReservedOnly {
        return Err(AppError::bad_request_code(
            "LETTER_MODE_INVALID",
            "Mode surat RESERVED_ONLY harus diubah sebelum diterbitkan",
        ));
    }
    if letter.subject.trim().is_empty() {
        return Err(AppError::bad_request(
            "Perihal surat wajib diisi sebelum diterbitkan",
        ));
    }
    Ok(())
}

async fn resolve_number_for_issue(
    tx: &mut Transaction<'_, Postgres>,
    letter: &OutgoingLetter,
    setting: &CorrespondenceSetting,
) -> Result<(i32, String), AppError> {
    if letter.status == OutgoingLetterStatus::Reserved {
        let seq = letter
            .sequence_number
            .ok_or_else(|| AppError::internal("Nomor urut reservasi tidak ditemukan"))?;
        let number = letter
            .letter_number
            .clone()
            .ok_or_else(|| AppError::internal("Nomor surat reservasi tidak ditemukan"))?;
        return Ok((seq, number));
    }
    let category = repo::find_category_for_share(tx, letter.category_id).await?;
    let seq = categories::allocate_next_sequence(tx, category.id, letter.letter_year).await?;
    let pattern = resolve_number_pattern(
        category.number_pattern.as_deref(),
        &setting.default_number_pattern,
    );
    let number = format_letter_number(
        pattern,
        seq,
        category.sequence_padding,
        &setting.institution_code,
        &category.code,
        letter.letter_date,
    );
    Ok((seq, number))
}

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<OutgoingLetter, AppError> {
    let actor_id = user.user_uuid()?;
    let setting = settings::get_or_bootstrap_setting(state).await?;
    let mut tx = state.pool.begin().await?;
    let existing = repo::lock_by_id_for_update(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Surat keluar tidak ditemukan"))?;
    validate_issue_preconditions(user, &existing)?;
    let signer = resolve_signer_for_issuance(&mut tx, existing.mode, existing.signer_id).await?;
    if existing.mode == OutgoingLetterMode::Composed
        && existing.layout_type == LetterLayoutType::Decree
    {
        let _ = require_valid_decree_sections(existing.decree_sections.as_ref())?;
    }
    let (sequence_number, letter_number) =
        resolve_number_for_issue(&mut tx, &existing, &setting).await?;
    let payload = IssueLetterDbPayload {
        sequence_number,
        letter_number,
        letterhead_snapshot: LetterheadSnapshot::from_setting(&setting),
        signer_snapshot: signer.as_ref().map(SignerSnapshot::from_signer),
    };
    let issued = repo::issue_locked_letter_in_tx(&mut tx, id, actor_id, &payload).await?;
    tx.commit().await?;
    write_outgoing_audit(
        state,
        &user.user_id,
        "correspondence-letters.issue",
        issued.id,
        json!({
            "categoryId": issued.category_id,
            "sequenceNumber": issued.sequence_number,
            "letterNumber": issued.letter_number,
        }),
    )
    .await;
    Ok(issued)
}
