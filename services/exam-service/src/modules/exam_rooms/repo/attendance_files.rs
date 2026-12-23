use std::str::FromStr;

use platform_core::error::AppError;
use serde_json::json;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::modules::exam_rooms::domain::attendance_scope::{
    AttendanceFile, AttendanceKind, AttendanceScope, NewAttendanceFile, attendance_scope_key,
};
use crate::modules::exam_rooms::domain::{NewExamSessionAuditLog, SessionAuditAction};

use super::acquire_xact_lock;
use super::audit::insert_audit_tx;

const COLS: &str = "id, event_id, kind, room_id, slot_id, day, storage_key, mime_type,
    size_bytes, original_name, uploaded_by_id, uploaded_at";

#[derive(sqlx::FromRow)]
struct AttendanceFileRow {
    id: Uuid,
    event_id: Uuid,
    kind: String,
    room_id: Option<Uuid>,
    slot_id: Option<Uuid>,
    day: String,
    storage_key: String,
    mime_type: String,
    size_bytes: i32,
    original_name: String,
    uploaded_by_id: Uuid,
    uploaded_at: jiff_sqlx::Timestamp,
}

impl TryFrom<AttendanceFileRow> for AttendanceFile {
    type Error = AppError;

    fn try_from(r: AttendanceFileRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: r.id,
            event_id: r.event_id,
            kind: AttendanceKind::from_str(&r.kind)?,
            room_id: r.room_id,
            slot_id: r.slot_id,
            day: r.day,
            storage_key: r.storage_key,
            mime_type: r.mime_type,
            size_bytes: r.size_bytes,
            original_name: r.original_name,
            uploaded_by_id: r.uploaded_by_id,
            uploaded_at: r.uploaded_at.to_jiff(),
        })
    }
}

async fn upsert_attendance_row_tx(
    conn: &mut PgConnection,
    input: &NewAttendanceFile,
    scope_key: &str,
) -> Result<AttendanceFile, AppError> {
    let sql = format!(
        "INSERT INTO exam_attendance_files
         (event_id, kind, room_id, slot_id, day, scope_key, storage_key, mime_type,
          size_bytes, original_name, uploaded_by_id, uploaded_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
         ON CONFLICT (scope_key) DO UPDATE
         SET storage_key = EXCLUDED.storage_key,
             mime_type = EXCLUDED.mime_type,
             size_bytes = EXCLUDED.size_bytes,
             original_name = EXCLUDED.original_name,
             uploaded_by_id = EXCLUDED.uploaded_by_id,
             uploaded_at = EXCLUDED.uploaded_at
         RETURNING {COLS}"
    );
    sqlx::query_as::<_, AttendanceFileRow>(sqlx::AssertSqlSafe(sql))
        .bind(input.event_id)
        .bind(input.kind.as_str())
        .bind(input.room_id)
        .bind(input.slot_id)
        .bind(&input.day)
        .bind(scope_key)
        .bind(&input.storage_key)
        .bind(&input.mime_type)
        .bind(input.size_bytes)
        .bind(&input.original_name)
        .bind(input.uploaded_by_id)
        .bind(jiff_sqlx::Timestamp::from(input.uploaded_at))
        .fetch_one(conn)
        .await?
        .try_into()
}

pub(crate) async fn upsert_attendance_file_with_audit(
    pool: &PgPool,
    input: &NewAttendanceFile,
) -> Result<(AttendanceFile, Option<AttendanceFile>), AppError> {
    let scope_key = attendance_scope_key(&AttendanceScope {
        event_id: input.event_id,
        kind: input.kind,
        room_id: input.room_id,
        slot_id: input.slot_id,
        day: input.day.clone(),
    });
    let mut tx = pool.begin().await?;
    acquire_xact_lock(&mut tx, &format!("exam:attendance:{scope_key}")).await?;
    let prev_sql =
        format!("SELECT {COLS} FROM exam_attendance_files WHERE scope_key = $1 FOR UPDATE");
    let previous = sqlx::query_as::<_, AttendanceFileRow>(sqlx::AssertSqlSafe(prev_sql))
        .bind(&scope_key)
        .fetch_optional(&mut *tx)
        .await?
        .map(TryInto::try_into)
        .transpose()?;
    let saved = upsert_attendance_row_tx(&mut tx, input, &scope_key).await?;
    insert_audit_tx(
        &mut tx,
        &NewExamSessionAuditLog {
            session_id: None,
            room_id: input.room_id,
            schedule_id: None,
            action: SessionAuditAction::UploadAttendanceFile,
            actor_id: input.uploaded_by_id,
            reason: format!("Daftar hadir {} {}", input.kind.as_str(), input.day),
            metadata: json!({
                "eventId": input.event_id,
                "kind": input.kind.as_str(),
                "day": input.day,
                "slotId": input.slot_id,
                "replaced": previous.is_some(),
                "fileMimeType": input.mime_type,
                "fileSizeBytes": input.size_bytes,
            }),
        },
    )
    .await?;
    tx.commit().await?;
    Ok((saved, previous))
}

pub(crate) async fn list_attendance_files(
    pool: &PgPool,
    event_id: Uuid,
    kind: Option<AttendanceKind>,
    day: Option<&str>,
) -> Result<Vec<AttendanceFile>, AppError> {
    let sql = format!(
        "SELECT {COLS} FROM exam_attendance_files
         WHERE event_id = $1
           AND ($2::text IS NULL OR kind = $2)
           AND ($3::text IS NULL OR day = $3)
         ORDER BY day ASC, uploaded_at ASC, id ASC"
    );
    let rows: Vec<AttendanceFileRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(event_id)
        .bind(kind.map(AttendanceKind::as_str))
        .bind(day)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}

pub(crate) async fn find_attendance_file_by_id(
    pool: &PgPool,
    event_id: Uuid,
    file_id: Uuid,
) -> Result<Option<AttendanceFile>, AppError> {
    let sql = format!("SELECT {COLS} FROM exam_attendance_files WHERE id = $1 AND event_id = $2");
    let row: Option<AttendanceFileRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(file_id)
        .bind(event_id)
        .fetch_optional(pool)
        .await?;
    row.map(TryInto::try_into).transpose()
}
