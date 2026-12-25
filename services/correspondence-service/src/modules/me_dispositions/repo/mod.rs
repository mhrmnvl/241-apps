mod commands;
mod queries;

use platform_core::error::AppError;
use sqlx::Row;
use sqlx::postgres::PgRow;

use crate::modules::incoming::domain::{DispositionStatus, IncomingLetterUrgency};
use crate::modules::me_dispositions::domain::{MyDisposition, MyDispositionIncomingLetter};

pub(in crate::modules::me_dispositions) use commands::{
    lock_mine_state_for_update, update_mine_in_tx,
};
pub(in crate::modules::me_dispositions) use queries::{find_mine_by_id, list_mine};

pub(super) const JOINED_COLS: &str = "d.id, d.incoming_letter_id, d.assignee_user_id, \
    d.assignee_name_snapshot, d.assignee_position_snapshot, d.instruction, d.due_date, \
    d.status, d.completion_note, d.assigned_by_id, d.updated_by_id, d.completed_at, \
    d.created_at, d.updated_at, \
    i.id AS letter_id, i.agenda_year, i.agenda_number, i.origin_letter_number, \
    i.letter_date, i.received_date, i.sender_name, i.subject, i.urgency, i.summary, \
    i.file_storage_key, i.file_original_name, i.file_mime_type, i.file_size_bytes";

pub(super) fn map_my_disposition(row: &PgRow) -> Result<MyDisposition, AppError> {
    let status_raw: String = row.try_get("status")?;
    let urgency_raw: String = row.try_get("urgency")?;
    Ok(MyDisposition {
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
        incoming_letter: MyDispositionIncomingLetter {
            id: row.try_get("letter_id")?,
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
        },
    })
}
