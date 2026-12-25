mod commands;
mod lifecycle_commands;
mod lookups;
mod queries;
mod retention;

use platform_core::error::AppError;
use serde::Serialize;
use sqlx::Row;
use sqlx::postgres::PgRow;

use crate::modules::categories::domain::LetterLayoutType;
use crate::modules::outgoing::domain::{OutgoingLetter, OutgoingLetterMode, OutgoingLetterStatus};
use crate::modules::outgoing::snapshot::{
    parse_optional_letterhead_snapshot, parse_optional_signer_snapshot,
};
use crate::shared::decree::parse_optional_decree_sections;

pub(in crate::modules::outgoing) use commands::{insert_letter_in_tx, update_letter_in_tx};
pub(in crate::modules::outgoing) use lifecycle_commands::{
    IssueLetterDbPayload, issue_locked_letter_in_tx, soft_delete_locked_letter_in_tx,
    void_locked_letter_in_tx,
};
pub(in crate::modules::outgoing) use lookups::{
    ensure_template_exists_in_tx, find_active_signer_in_tx, find_category_for_share,
    find_signer_in_tx,
};
pub(in crate::modules::outgoing) use queries::{find_by_id, list_paginated, lock_by_id_for_update};
pub(in crate::modules::outgoing) use retention::{is_archive_key_referenced, set_archive_file};

pub(super) const OUTGOING_COLS: &str = "id, category_id, template_id, mode, status, layout_type, \
    letter_year, sequence_number, letter_number, letter_date, hijri_date_text, city, subject, \
    recipient_summary, attachment_label, show_recipient_block, recipient_html, show_basmalah, \
    show_hijri_date, show_closing_motto, body_html, decree_sections, has_appendix, appendix_title, \
    appendix_html, signer_id, use_digital_signature, use_digital_stamp, subject_entity_type, \
    subject_entity_id, letterhead_snapshot, signer_snapshot, archive_file_storage_key, \
    archive_file_original_name, archive_file_mime_type, archive_file_size_bytes, issued_at, \
    issued_by_id, voided_at, voided_by_id, void_reason, notes, created_by_id, updated_by_id, \
    created_at, updated_at";

pub(super) fn serialize_opt_json<T: Serialize>(
    value: Option<&T>,
    label: &str,
) -> Result<Option<serde_json::Value>, AppError> {
    value
        .map(serde_json::to_value)
        .transpose()
        .map_err(|err| AppError::internal(format!("failed to serialize {label}: {err}")))
}

#[expect(
    clippy::too_many_lines,
    reason = "Pure 1-to-1 column mapping into 46-field OutgoingLetter DTO"
)]
pub(super) fn map_outgoing_letter(row: &PgRow) -> Result<OutgoingLetter, AppError> {
    let mode_raw: String = row.try_get("mode")?;
    let status_raw: String = row.try_get("status")?;
    let layout_raw: String = row.try_get("layout_type")?;
    let decree_raw: Option<serde_json::Value> = row.try_get("decree_sections")?;
    let letterhead_raw: Option<serde_json::Value> = row.try_get("letterhead_snapshot")?;
    let signer_raw: Option<serde_json::Value> = row.try_get("signer_snapshot")?;
    Ok(OutgoingLetter {
        id: row.try_get("id")?,
        category_id: row.try_get("category_id")?,
        template_id: row.try_get("template_id")?,
        mode: OutgoingLetterMode::from_db(&mode_raw)?,
        status: OutgoingLetterStatus::from_db(&status_raw)?,
        layout_type: LetterLayoutType::from_db(&layout_raw)?,
        letter_year: row.try_get("letter_year")?,
        sequence_number: row.try_get("sequence_number")?,
        letter_number: row.try_get("letter_number")?,
        letter_date: row.try_get::<jiff_sqlx::Date, _>("letter_date")?.to_jiff(),
        hijri_date_text: row.try_get("hijri_date_text")?,
        city: row.try_get("city")?,
        subject: row.try_get("subject")?,
        recipient_summary: row.try_get("recipient_summary")?,
        attachment_label: row.try_get("attachment_label")?,
        show_recipient_block: row.try_get("show_recipient_block")?,
        recipient_html: row.try_get("recipient_html")?,
        show_basmalah: row.try_get("show_basmalah")?,
        show_hijri_date: row.try_get("show_hijri_date")?,
        show_closing_motto: row.try_get("show_closing_motto")?,
        body_html: row.try_get("body_html")?,
        decree_sections: parse_optional_decree_sections(decree_raw)?,
        has_appendix: row.try_get("has_appendix")?,
        appendix_title: row.try_get("appendix_title")?,
        appendix_html: row.try_get("appendix_html")?,
        signer_id: row.try_get("signer_id")?,
        use_digital_signature: row.try_get("use_digital_signature")?,
        use_digital_stamp: row.try_get("use_digital_stamp")?,
        subject_entity_type: row.try_get("subject_entity_type")?,
        subject_entity_id: row.try_get("subject_entity_id")?,
        letterhead_snapshot: parse_optional_letterhead_snapshot(letterhead_raw)?,
        signer_snapshot: parse_optional_signer_snapshot(signer_raw)?,
        archive_file_storage_key: row.try_get("archive_file_storage_key")?,
        archive_file_original_name: row.try_get("archive_file_original_name")?,
        archive_file_mime_type: row.try_get("archive_file_mime_type")?,
        archive_file_size_bytes: row.try_get("archive_file_size_bytes")?,
        issued_at: row
            .try_get::<Option<jiff_sqlx::Timestamp>, _>("issued_at")?
            .map(jiff_sqlx::Timestamp::to_jiff),
        issued_by_id: row.try_get("issued_by_id")?,
        issued_by_name: None,
        voided_at: row
            .try_get::<Option<jiff_sqlx::Timestamp>, _>("voided_at")?
            .map(jiff_sqlx::Timestamp::to_jiff),
        voided_by_id: row.try_get("voided_by_id")?,
        voided_by_name: None,
        void_reason: row.try_get("void_reason")?,
        notes: row.try_get("notes")?,
        created_by_id: row.try_get("created_by_id")?,
        created_by_name: None,
        updated_by_id: row.try_get("updated_by_id")?,
        updated_by_name: None,
        created_at: row
            .try_get::<jiff_sqlx::Timestamp, _>("created_at")?
            .to_jiff(),
        updated_at: row
            .try_get::<jiff_sqlx::Timestamp, _>("updated_at")?
            .to_jiff(),
    })
}
