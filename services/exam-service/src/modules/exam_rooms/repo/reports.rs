use std::collections::HashMap;
use std::str::FromStr;

use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::reports::{
    ExamRoomReport, ExamRoomReportAttachment, RoomExecutionCondition, RoomReportStatus,
};

pub(crate) const REPORT_COLS: &str = "id, room_id, supervisor_slot_id, condition, incident_notes,
    submitted_by_user_id, submitted_at, verified_by_user_id, verified_at, status,
    attachment_storage_key, attachment_mime_type, attachment_size_bytes,
    attachment_original_name, attachment_uploaded_by_id, attachment_uploaded_at,
    created_at, updated_at";

#[derive(sqlx::FromRow)]
pub(crate) struct ReportRow {
    id: Uuid,
    room_id: Uuid,
    supervisor_slot_id: Uuid,
    condition: String,
    incident_notes: Option<String>,
    submitted_by_user_id: Option<Uuid>,
    submitted_at: Option<jiff_sqlx::Timestamp>,
    verified_by_user_id: Option<Uuid>,
    verified_at: Option<jiff_sqlx::Timestamp>,
    status: String,
    attachment_storage_key: Option<String>,
    attachment_mime_type: Option<String>,
    attachment_size_bytes: Option<i32>,
    attachment_original_name: Option<String>,
    attachment_uploaded_by_id: Option<Uuid>,
    attachment_uploaded_at: Option<jiff_sqlx::Timestamp>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<ReportRow> for ExamRoomReport {
    type Error = ExamError;

    fn try_from(r: ReportRow) -> Result<Self, Self::Error> {
        let attachment = match (
            r.attachment_storage_key,
            r.attachment_mime_type,
            r.attachment_size_bytes,
            r.attachment_original_name,
            r.attachment_uploaded_by_id,
            r.attachment_uploaded_at.map(jiff_sqlx::Timestamp::to_jiff),
        ) {
            (
                Some(storage_key),
                Some(mime_type),
                Some(size_bytes),
                Some(original_name),
                Some(uploaded_by_id),
                Some(uploaded_at),
            ) => Some(ExamRoomReportAttachment {
                storage_key,
                mime_type,
                size_bytes,
                original_name,
                uploaded_by_id,
                uploaded_at,
            }),
            _ => None,
        };
        Ok(Self {
            id: r.id,
            room_id: r.room_id,
            supervisor_slot_id: r.supervisor_slot_id,
            condition: RoomExecutionCondition::from_str(&r.condition)?,
            incident_notes: r.incident_notes,
            submitted_by_user_id: r.submitted_by_user_id,
            submitted_at: r.submitted_at.map(jiff_sqlx::Timestamp::to_jiff),
            verified_by_user_id: r.verified_by_user_id,
            verified_at: r.verified_at.map(jiff_sqlx::Timestamp::to_jiff),
            status: RoomReportStatus::from_str(&r.status)?,
            attachment,
            created_at: r.created_at.to_jiff(),
            updated_at: r.updated_at.to_jiff(),
        })
    }
}

pub(crate) async fn find_report_by_slot(
    pool: &PgPool,
    room_id: Uuid,
    slot_id: Uuid,
) -> Result<Option<ExamRoomReport>, ExamError> {
    let sql = format!(
        "SELECT {REPORT_COLS} FROM exam_room_reports
         WHERE room_id = $1 AND supervisor_slot_id = $2"
    );
    let row: Option<ReportRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(room_id)
        .bind(slot_id)
        .fetch_optional(pool)
        .await?;
    row.map(TryInto::try_into).transpose()
}

pub(crate) async fn list_reports_by_slots(
    pool: &PgPool,
    slot_ids: &[Uuid],
) -> Result<HashMap<Uuid, ExamRoomReport>, ExamError> {
    if slot_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let sql = format!(
        "SELECT {REPORT_COLS} FROM exam_room_reports
         WHERE supervisor_slot_id = ANY($1)
         ORDER BY created_at ASC, id ASC"
    );
    let rows: Vec<ReportRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(slot_ids)
        .fetch_all(pool)
        .await?;
    let mut out = HashMap::with_capacity(rows.len());
    for row in rows {
        let report: ExamRoomReport = row.try_into()?;
        out.insert(report.supervisor_slot_id, report);
    }
    Ok(out)
}

pub(crate) async fn ensure_report(
    pool: &PgPool,
    room_id: Uuid,
    slot_id: Uuid,
) -> Result<ExamRoomReport, ExamError> {
    sqlx::query(
        "INSERT INTO exam_room_reports (room_id, supervisor_slot_id)
         VALUES ($1, $2)
         ON CONFLICT (supervisor_slot_id) DO NOTHING",
    )
    .bind(room_id)
    .bind(slot_id)
    .execute(pool)
    .await?;
    find_report_by_slot(pool, room_id, slot_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Berita acara tidak ditemukan"))
}
