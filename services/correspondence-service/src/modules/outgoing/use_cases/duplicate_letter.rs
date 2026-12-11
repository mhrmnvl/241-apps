use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::time::jakarta_date;
use serde_json::json;
use uuid::Uuid;

use crate::modules::outgoing::domain::{
    NewOutgoingLetterRecord, OutgoingLetter, OutgoingLetterMode, OutgoingLetterStatus,
};
use crate::modules::outgoing::repo;
use crate::modules::outgoing::use_cases::{has_sign_digital, write_outgoing_audit};
use crate::shared::hijri::format_hijri_date;
use crate::state::CorrespondenceState;

fn build_duplicate_record(
    existing: OutgoingLetter,
    actor_id: Uuid,
    letter_date: Date,
    can_sign_digital: bool,
) -> NewOutgoingLetterRecord {
    let mode = if existing.mode == OutgoingLetterMode::ReservedOnly {
        OutgoingLetterMode::Composed
    } else {
        existing.mode
    };
    NewOutgoingLetterRecord {
        category_id: existing.category_id,
        template_id: existing.template_id,
        mode,
        status: OutgoingLetterStatus::Draft,
        layout_type: existing.layout_type,
        letter_year: i32::from(letter_date.year()),
        sequence_number: None,
        letter_number: None,
        letter_date,
        hijri_date_text: format_hijri_date(letter_date),
        city: existing.city,
        subject: existing.subject,
        recipient_summary: existing.recipient_summary,
        attachment_label: existing.attachment_label,
        show_recipient_block: existing.show_recipient_block,
        recipient_html: existing.recipient_html,
        show_basmalah: existing.show_basmalah,
        show_hijri_date: existing.show_hijri_date,
        show_closing_motto: existing.show_closing_motto,
        body_html: existing.body_html,
        decree_sections: existing.decree_sections,
        has_appendix: existing.has_appendix,
        appendix_title: existing.appendix_title,
        appendix_html: existing.appendix_html,
        signer_id: existing.signer_id,
        use_digital_signature: can_sign_digital && existing.use_digital_signature,
        use_digital_stamp: can_sign_digital && existing.use_digital_stamp,
        subject_entity_type: existing.subject_entity_type,
        subject_entity_id: existing.subject_entity_id,
        letterhead_snapshot: None,
        signer_snapshot: None,
        issued_at: None,
        issued_by_id: None,
        notes: existing.notes,
        created_by_id: actor_id,
    }
}

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<OutgoingLetter, AppError> {
    let actor_id = user.user_uuid()?;
    let can_sign_digital = has_sign_digital(user);
    let existing = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Surat keluar tidak ditemukan"))?;
    let source_id = existing.id;
    let letter_date = jakarta_date(Timestamp::now(), &state.tz);
    let mut tx = state.pool.begin().await?;
    let _ = repo::find_category_for_share(&mut tx, existing.category_id).await?;
    let record = build_duplicate_record(existing, actor_id, letter_date, can_sign_digital);
    let duplicated = repo::insert_letter_in_tx(&mut tx, &record).await?;
    tx.commit().await?;
    write_outgoing_audit(
        state,
        &user.user_id,
        "correspondence-letters.duplicate",
        duplicated.id,
        json!({
            "sourceId": source_id,
            "categoryId": duplicated.category_id,
            "mode": duplicated.mode,
        }),
    )
    .await;
    Ok(duplicated)
}
