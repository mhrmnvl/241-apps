use jiff::Timestamp;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::{Value, json};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::categories;
use crate::modules::categories::domain::LetterCategory;
use crate::modules::outgoing::domain::{
    CreateOutgoingLetterInput, LetterheadSnapshot, NewOutgoingLetterRecord, OutgoingLetter,
    OutgoingLetterStatus, SignerSnapshot, ValidatedCreateOutgoing,
};
use crate::modules::outgoing::number_policy::{format_letter_number, resolve_number_pattern};
use crate::modules::outgoing::repo;
use crate::modules::outgoing::use_cases::{
    assert_sign_digital, resolve_signer_for_issuance, write_outgoing_audit,
};
use crate::modules::settings;
use crate::modules::settings::domain::CorrespondenceSetting;
use crate::modules::signers::domain::CorrespondenceSigner;
use crate::modules::signers::people::SignerPeople;
use crate::state::CorrespondenceState;

struct IssuedAllocation {
    status: OutgoingLetterStatus,
    sequence_number: Option<i32>,
    letter_number: Option<String>,
    letterhead_snapshot: Option<LetterheadSnapshot>,
    signer_snapshot: Option<SignerSnapshot>,
    issued_at: Option<Timestamp>,
    issued_by_id: Option<Uuid>,
}

async fn resolve_signer_for_create(
    tx: &mut Transaction<'_, Postgres>,
    valid: &ValidatedCreateOutgoing,
    people: &SignerPeople,
) -> Result<Option<CorrespondenceSigner>, AppError> {
    if valid.issue_immediately {
        return resolve_signer_for_issuance(tx, valid.mode, valid.signer_id, people).await;
    }
    if let Some(signer_id) = valid.signer_id {
        let _ = repo::find_signer_in_tx(tx, signer_id)
            .await?
            .ok_or_else(|| AppError::not_found("SIGNER_NOT_FOUND"))?;
    }
    Ok(None)
}

async fn allocate_if_immediate(
    tx: &mut Transaction<'_, Postgres>,
    valid: &ValidatedCreateOutgoing,
    category: &LetterCategory,
    setting: &CorrespondenceSetting,
    signer: Option<&CorrespondenceSigner>,
    actor_id: Uuid,
    now: Timestamp,
) -> Result<IssuedAllocation, AppError> {
    if !valid.issue_immediately {
        return Ok(IssuedAllocation {
            status: OutgoingLetterStatus::Draft,
            sequence_number: None,
            letter_number: None,
            letterhead_snapshot: None,
            signer_snapshot: None,
            issued_at: None,
            issued_by_id: None,
        });
    }
    let seq = categories::allocate_next_sequence(tx, category.id, valid.letter_year).await?;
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
    Ok(IssuedAllocation {
        status: OutgoingLetterStatus::Issued,
        sequence_number: Some(seq),
        letter_number: Some(number),
        letterhead_snapshot: Some(LetterheadSnapshot::from_setting(setting)),
        signer_snapshot: signer.map(SignerSnapshot::from_signer),
        issued_at: Some(now),
        issued_by_id: Some(actor_id),
    })
}

fn build_record(
    valid: ValidatedCreateOutgoing,
    alloc: IssuedAllocation,
    actor_id: Uuid,
) -> NewOutgoingLetterRecord {
    NewOutgoingLetterRecord {
        category_id: valid.category_id,
        template_id: valid.template_id,
        mode: valid.mode,
        status: alloc.status,
        layout_type: valid.layout_type,
        letter_year: valid.letter_year,
        sequence_number: alloc.sequence_number,
        letter_number: alloc.letter_number,
        letter_date: valid.letter_date,
        hijri_date_text: valid.hijri_date_text,
        city: valid.city,
        subject: valid.subject,
        recipient_summary: valid.recipient_summary,
        attachment_label: valid.attachment_label,
        show_recipient_block: valid.show_recipient_block,
        recipient_html: valid.recipient_html,
        show_basmalah: valid.show_basmalah,
        show_hijri_date: valid.show_hijri_date,
        show_closing_motto: valid.show_closing_motto,
        body_html: valid.body_html,
        decree_sections: valid.decree_sections,
        has_appendix: valid.has_appendix,
        appendix_title: valid.appendix_title,
        appendix_html: valid.appendix_html,
        signer_id: valid.signer_id,
        use_digital_signature: valid.use_digital_signature,
        use_digital_stamp: valid.use_digital_stamp,
        subject_entity_type: valid.subject_entity_type,
        subject_entity_id: valid.subject_entity_id,
        letterhead_snapshot: alloc.letterhead_snapshot,
        signer_snapshot: alloc.signer_snapshot,
        issued_at: alloc.issued_at,
        issued_by_id: alloc.issued_by_id,
        notes: valid.notes,
        created_by_id: actor_id,
    }
}

fn audit_details(created: &OutgoingLetter, issue_immediately: bool) -> Value {
    json!({
        "categoryId": created.category_id,
        "mode": created.mode,
        "status": created.status,
        "letterNumber": created.letter_number,
        "issueImmediately": issue_immediately,
    })
}

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    input: CreateOutgoingLetterInput,
) -> Result<OutgoingLetter, AppError> {
    if input.use_digital_signature.unwrap_or(false) || input.use_digital_stamp.unwrap_or(false) {
        assert_sign_digital(user)?;
    }
    let actor_id = user.user_uuid()?;
    let setting = settings::get_or_bootstrap_setting(state).await?;
    let people = if input.issue_immediately.unwrap_or(false) {
        SignerPeople::load(state).await?
    } else {
        SignerPeople::default()
    };
    let now = Timestamp::now();
    let mut tx = state.pool.begin().await?;
    let category = repo::find_category_for_share(&mut tx, input.category_id).await?;
    let valid = input.validate(
        category.default_layout,
        &setting.default_city,
        now,
        &state.tz,
    )?;
    if let Some(template_id) = valid.template_id {
        repo::ensure_template_exists_in_tx(&mut tx, template_id).await?;
    }
    let signer = resolve_signer_for_create(&mut tx, &valid, &people).await?;
    let issue_immediately = valid.issue_immediately;
    let alloc = allocate_if_immediate(
        &mut tx,
        &valid,
        &category,
        &setting,
        signer.as_ref(),
        actor_id,
        now,
    )
    .await?;
    let record = build_record(valid, alloc, actor_id);
    let created = repo::insert_letter_in_tx(&mut tx, &record).await?;
    tx.commit().await?;
    write_outgoing_audit(
        state,
        &user.user_id,
        "correspondence-letters.create",
        created.id,
        audit_details(&created, issue_immediately),
    )
    .await;
    Ok(created)
}
