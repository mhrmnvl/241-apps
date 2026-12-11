use jiff::Timestamp;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::categories;
use crate::modules::outgoing::domain::{
    NewOutgoingLetterRecord, OutgoingLetter, OutgoingLetterStatus, ReserveOutgoingLetterInput,
    ValidatedReserveOutgoing,
};
use crate::modules::outgoing::number_policy::{format_letter_number, resolve_number_pattern};
use crate::modules::outgoing::repo;
use crate::modules::outgoing::use_cases::write_outgoing_audit;
use crate::modules::settings;
use crate::state::CorrespondenceState;

fn build_reserved_record(
    valid: ValidatedReserveOutgoing,
    sequence_number: i32,
    letter_number: String,
    actor_id: Uuid,
) -> NewOutgoingLetterRecord {
    NewOutgoingLetterRecord {
        category_id: valid.category_id,
        template_id: None,
        mode: valid.mode,
        status: OutgoingLetterStatus::Reserved,
        layout_type: valid.layout_type,
        letter_year: valid.letter_year,
        sequence_number: Some(sequence_number),
        letter_number: Some(letter_number),
        letter_date: valid.letter_date,
        hijri_date_text: valid.hijri_date_text,
        city: valid.city,
        subject: valid.subject,
        recipient_summary: valid.recipient_summary,
        attachment_label: "-".to_owned(),
        show_recipient_block: true,
        recipient_html: None,
        show_basmalah: false,
        show_hijri_date: true,
        show_closing_motto: true,
        body_html: None,
        decree_sections: None,
        has_appendix: false,
        appendix_title: None,
        appendix_html: None,
        signer_id: None,
        use_digital_signature: false,
        use_digital_stamp: false,
        subject_entity_type: None,
        subject_entity_id: None,
        letterhead_snapshot: None,
        signer_snapshot: None,
        issued_at: None,
        issued_by_id: None,
        notes: valid.notes,
        created_by_id: actor_id,
    }
}

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    input: ReserveOutgoingLetterInput,
) -> Result<OutgoingLetter, AppError> {
    let actor_id = user.user_uuid()?;
    let setting = settings::get_or_bootstrap_setting(state).await?;
    let now = Timestamp::now();
    let mut tx = state.pool.begin().await?;
    let category = repo::find_category_for_share(&mut tx, input.category_id).await?;
    let valid = input.validate(
        category.default_layout,
        &setting.default_city,
        now,
        &state.tz,
    )?;
    let seq = categories::allocate_next_sequence(&mut tx, category.id, valid.letter_year).await?;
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
        valid.letter_date,
    );
    let record = build_reserved_record(valid, seq, number, actor_id);
    let reserved = repo::insert_letter_in_tx(&mut tx, &record).await?;
    tx.commit().await?;
    write_outgoing_audit(
        state,
        &user.user_id,
        "correspondence-letters.reserve",
        reserved.id,
        json!({
            "categoryId": reserved.category_id,
            "letterYear": reserved.letter_year,
            "sequenceNumber": reserved.sequence_number,
            "letterNumber": reserved.letter_number,
        }),
    )
    .await;
    Ok(reserved)
}
