mod commands;
mod disposition_repo;
mod queries;

use platform_core::error::AppError;
use sqlx::Row;
use sqlx::postgres::PgRow;

use crate::modules::incoming::domain::{
    DispositionDto, DispositionStatus, IncomingDispositionStatus, IncomingLetter,
    IncomingLetterUrgency,
};

pub(in crate::modules::incoming) use commands::{
    allocate_agenda_number_in_tx, insert_incoming_in_tx, set_incoming_file,
    soft_delete_incoming_with_dispositions_in_tx, update_incoming_in_tx,
};
pub(in crate::modules::incoming) use disposition_repo::{
    NewDispositionRecord, insert_disposition_in_tx, list_by_incoming_id_in_tx,
    list_by_incoming_ids, lock_active_disposition_for_update, soft_delete_disposition,
    update_disposition_in_tx,
};
pub(in crate::modules::incoming) use queries::{
    exists_active, find_by_id, list_paginated, lock_by_id_for_share, lock_by_id_for_update,
};

pub(super) const INCOMING_COLS: &str = "id, agenda_year, agenda_number, origin_letter_number, \
    letter_date, received_date, sender_name, subject, urgency, summary, file_storage_key, \
    file_original_name, file_mime_type, file_size_bytes, created_by_id, updated_by_id, \
    created_at, updated_at";

pub(super) const DISPOSITION_COLS: &str = "id, incoming_letter_id, assignee_user_id, \
    assignee_name_snapshot, assignee_position_snapshot, instruction, due_date, status, \
    completion_note, assigned_by_id, updated_by_id, completed_at, created_at, updated_at";

pub(super) const DISPOSITION_COLS_ALIASED: &str = "d.id, d.incoming_letter_id, \
    d.assignee_user_id, d.assignee_name_snapshot, d.assignee_position_snapshot, d.instruction, \
    d.due_date, d.status, d.completion_note, d.assigned_by_id, d.updated_by_id, d.completed_at, \
    d.created_at, d.updated_at";

pub(super) fn map_incoming_letter(row: &PgRow) -> Result<IncomingLetter, AppError> {
    let urgency_raw: String = row.try_get("urgency")?;
    Ok(IncomingLetter {
        id: row.try_get("id")?,
        agenda_year: row.try_get("agenda_year")?,
        agenda_number: row.try_get("agenda_number")?,
        origin_letter_number: row.try_get("origin_letter_number")?,
        letter_date: row.try_get::<jiff_sqlx::Date, _>("letter_date")?.to_jiff(),
        received_date: row
            .try_get::<jiff_sqlx::Date, _>("received_date")?
            .to_jiff(),
        sender_name: row.try_get("sender_name")?,
        subject: row.try_get("subject")?,
        urgency: IncomingLetterUrgency::from_db(&urgency_raw)?,
        summary: row.try_get("summary")?,
        file_storage_key: row.try_get("file_storage_key")?,
        file_original_name: row.try_get("file_original_name")?,
        file_mime_type: row.try_get("file_mime_type")?,
        file_size_bytes: row.try_get("file_size_bytes")?,
        disposition_status: IncomingDispositionStatus::None,
        dispositions: Vec::new(),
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

pub(super) fn map_disposition(row: &PgRow) -> Result<DispositionDto, AppError> {
    let status_raw: String = row.try_get("status")?;
    Ok(DispositionDto {
        id: row.try_get("id")?,
        incoming_letter_id: row.try_get("incoming_letter_id")?,
        assignee_user_id: row.try_get("assignee_user_id")?,
        assignee_name_snapshot: row.try_get("assignee_name_snapshot")?,
        assignee_position_snapshot: row.try_get("assignee_position_snapshot")?,
        instruction: row.try_get("instruction")?,
        due_date: row
            .try_get::<Option<jiff_sqlx::Date>, _>("due_date")?
            .map(jiff_sqlx::Date::to_jiff),
        status: DispositionStatus::from_db(&status_raw)?,
        completion_note: row.try_get("completion_note")?,
        assigned_by_id: row.try_get("assigned_by_id")?,
        assigned_by_name: None,
        updated_by_id: row.try_get("updated_by_id")?,
        updated_by_name: None,
        completed_at: row
            .try_get::<Option<jiff_sqlx::Timestamp>, _>("completed_at")?
            .map(jiff_sqlx::Timestamp::to_jiff),
        created_at: row
            .try_get::<jiff_sqlx::Timestamp, _>("created_at")?
            .to_jiff(),
        updated_at: row
            .try_get::<jiff_sqlx::Timestamp, _>("updated_at")?
            .to_jiff(),
    })
}
