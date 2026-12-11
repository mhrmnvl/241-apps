use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::categories::domain::LetterLayoutType;
use crate::modules::outgoing::domain::{
    NewOutgoingLetterRecord, OutgoingLetter, OutgoingLetterMode, ValidatedUpdateOutgoing,
};
use crate::modules::outgoing::repo::{OUTGOING_COLS, map_outgoing_letter, serialize_opt_json};

#[expect(
    clippy::too_many_lines,
    reason = "Single atomic INSERT binds 35 schema columns of outgoing_letters"
)]
pub(in crate::modules::outgoing) async fn insert_letter_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    rec: &NewOutgoingLetterRecord,
) -> Result<OutgoingLetter, AppError> {
    let decree_json = serialize_opt_json(rec.decree_sections.as_ref(), "decree_sections")?;
    let letterhead_json =
        serialize_opt_json(rec.letterhead_snapshot.as_ref(), "letterhead_snapshot")?;
    let signer_json = serialize_opt_json(rec.signer_snapshot.as_ref(), "signer_snapshot")?;
    let sql = format!(
        "INSERT INTO outgoing_letters (
            category_id, template_id, mode, status, layout_type, letter_year, sequence_number,
            letter_number, letter_date, hijri_date_text, city, subject, recipient_summary,
            attachment_label, show_recipient_block, recipient_html, show_basmalah, show_hijri_date,
            show_closing_motto, body_html, decree_sections, has_appendix, appendix_title,
            appendix_html, signer_id, use_digital_signature, use_digital_stamp,
            subject_entity_type, subject_entity_id, letterhead_snapshot, signer_snapshot,
            issued_at, issued_by_id, notes, created_by_id
         ) VALUES (
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18,
            $19, $20, $21, $22, $23, $24, $25, $26, $27, $28, $29, $30, $31, $32, $33, $34, $35
         ) RETURNING {OUTGOING_COLS}"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(rec.category_id)
        .bind(rec.template_id)
        .bind(rec.mode.as_db())
        .bind(rec.status.as_db())
        .bind(rec.layout_type.as_db())
        .bind(rec.letter_year)
        .bind(rec.sequence_number)
        .bind(&rec.letter_number)
        .bind(rec.letter_date.to_sqlx())
        .bind(&rec.hijri_date_text)
        .bind(&rec.city)
        .bind(&rec.subject)
        .bind(&rec.recipient_summary)
        .bind(&rec.attachment_label)
        .bind(rec.show_recipient_block)
        .bind(&rec.recipient_html)
        .bind(rec.show_basmalah)
        .bind(rec.show_hijri_date)
        .bind(rec.show_closing_motto)
        .bind(&rec.body_html)
        .bind(decree_json)
        .bind(rec.has_appendix)
        .bind(&rec.appendix_title)
        .bind(&rec.appendix_html)
        .bind(rec.signer_id)
        .bind(rec.use_digital_signature)
        .bind(rec.use_digital_stamp)
        .bind(&rec.subject_entity_type)
        .bind(rec.subject_entity_id)
        .bind(letterhead_json)
        .bind(signer_json)
        .bind(rec.issued_at.map(ToSqlx::to_sqlx))
        .bind(rec.issued_by_id)
        .bind(&rec.notes)
        .bind(rec.created_by_id)
        .fetch_one(&mut **tx)
        .await?;
    map_outgoing_letter(&row)
}

#[expect(
    clippy::too_many_lines,
    reason = "Single atomic PATCH binds 27 updatable columns with PatchField guards"
)]
pub(in crate::modules::outgoing) async fn update_letter_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    actor_id: Uuid,
    input: &ValidatedUpdateOutgoing,
) -> Result<OutgoingLetter, AppError> {
    let decree_json = serialize_opt_json(input.decree_sections.value(), "decree_sections")?;
    let sql = format!(
        "UPDATE outgoing_letters
         SET category_id = COALESCE($3, category_id),
             template_id = CASE WHEN $4 THEN $5 ELSE template_id END,
             mode = COALESCE($6, mode),
             layout_type = COALESCE($7, layout_type),
             letter_date = COALESCE($8, letter_date),
             letter_year = COALESCE($9, letter_year),
             hijri_date_text = CASE WHEN $10 THEN $11 ELSE hijri_date_text END,
             city = COALESCE($12, city),
             subject = COALESCE($13, subject),
             recipient_summary = CASE WHEN $14 THEN $15 ELSE recipient_summary END,
             attachment_label = COALESCE($16, attachment_label),
             show_recipient_block = COALESCE($17, show_recipient_block),
             recipient_html = CASE WHEN $18 THEN $19 ELSE recipient_html END,
             show_basmalah = COALESCE($20, show_basmalah),
             show_hijri_date = COALESCE($21, show_hijri_date),
             show_closing_motto = COALESCE($22, show_closing_motto),
             body_html = CASE WHEN $23 THEN $24 ELSE body_html END,
             decree_sections = CASE WHEN $25 THEN $26 ELSE decree_sections END,
             has_appendix = COALESCE($27, has_appendix),
             appendix_title = CASE WHEN $28 THEN $29 ELSE appendix_title END,
             appendix_html = CASE WHEN $30 THEN $31 ELSE appendix_html END,
             signer_id = CASE WHEN $32 THEN $33 ELSE signer_id END,
             use_digital_signature = COALESCE($34, use_digital_signature),
             use_digital_stamp = COALESCE($35, use_digital_stamp),
             subject_entity_type = CASE WHEN $36 THEN $37 ELSE subject_entity_type END,
             subject_entity_id = CASE WHEN $38 THEN $39 ELSE subject_entity_id END,
             notes = CASE WHEN $40 THEN $41 ELSE notes END,
             updated_by_id = $2,
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING {OUTGOING_COLS}"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(actor_id)
        .bind(input.category_id)
        .bind(input.template_id.is_changed())
        .bind(input.template_id.value())
        .bind(input.mode.map(OutgoingLetterMode::as_db))
        .bind(input.layout_type.map(LetterLayoutType::as_db))
        .bind(input.letter_date.map(ToSqlx::to_sqlx))
        .bind(input.letter_year)
        .bind(input.hijri_date_text.is_changed())
        .bind(input.hijri_date_text.value())
        .bind(&input.city)
        .bind(&input.subject)
        .bind(input.recipient_summary.is_changed())
        .bind(input.recipient_summary.value())
        .bind(&input.attachment_label)
        .bind(input.show_recipient_block)
        .bind(input.recipient_html.is_changed())
        .bind(input.recipient_html.value())
        .bind(input.show_basmalah)
        .bind(input.show_hijri_date)
        .bind(input.show_closing_motto)
        .bind(input.body_html.is_changed())
        .bind(input.body_html.value())
        .bind(input.decree_sections.is_changed())
        .bind(decree_json)
        .bind(input.has_appendix)
        .bind(input.appendix_title.is_changed())
        .bind(input.appendix_title.value())
        .bind(input.appendix_html.is_changed())
        .bind(input.appendix_html.value())
        .bind(input.signer_id.is_changed())
        .bind(input.signer_id.value())
        .bind(input.use_digital_signature)
        .bind(input.use_digital_stamp)
        .bind(input.subject_entity_type.is_changed())
        .bind(input.subject_entity_type.value())
        .bind(input.subject_entity_id.is_changed())
        .bind(input.subject_entity_id.value())
        .bind(input.notes.is_changed())
        .bind(input.notes.value())
        .fetch_one(&mut **tx)
        .await?;
    map_outgoing_letter(&row)
}
