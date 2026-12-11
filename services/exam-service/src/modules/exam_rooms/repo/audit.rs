use std::str::FromStr;

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::{
    ExamSessionAuditLog, NewExamSessionAuditLog, SessionAuditAction,
};

#[derive(sqlx::FromRow)]
struct AuditRow {
    id: Uuid,
    session_id: Option<Uuid>,
    room_id: Option<Uuid>,
    schedule_id: Option<Uuid>,
    action: String,
    actor_id: Uuid,
    reason: String,
    metadata: serde_json::Value,
    created_at: DateTime<Utc>,
}

impl TryFrom<AuditRow> for ExamSessionAuditLog {
    type Error = ExamError;

    fn try_from(row: AuditRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            session_id: row.session_id,
            room_id: row.room_id,
            schedule_id: row.schedule_id,
            action: SessionAuditAction::from_str(&row.action)?,
            actor_id: row.actor_id,
            reason: row.reason,
            metadata: row.metadata,
            created_at: row.created_at,
        })
    }
}

pub(crate) async fn insert_audit_tx(
    conn: &mut PgConnection,
    input: &NewExamSessionAuditLog,
) -> Result<ExamSessionAuditLog, ExamError> {
    let row: AuditRow = sqlx::query_as(
        "INSERT INTO exam_session_audit_logs
         (session_id, room_id, schedule_id, action, actor_id, reason, metadata)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING id, session_id, room_id, schedule_id, action, actor_id, reason, metadata, created_at",
    )
    .bind(input.session_id)
    .bind(input.room_id)
    .bind(input.schedule_id)
    .bind(input.action.as_str())
    .bind(input.actor_id)
    .bind(&input.reason)
    .bind(&input.metadata)
    .fetch_one(conn)
    .await?;
    row.try_into()
}

pub(crate) async fn write_audit_log(
    pool: &PgPool,
    input: &NewExamSessionAuditLog,
) -> Result<ExamSessionAuditLog, ExamError> {
    let mut conn = pool.acquire().await?;
    insert_audit_tx(&mut conn, input).await
}

pub(crate) async fn list_audit_logs_by_room(
    pool: &PgPool,
    room_id: Uuid,
) -> Result<Vec<ExamSessionAuditLog>, ExamError> {
    let rows: Vec<AuditRow> = sqlx::query_as(
        "SELECT id, session_id, room_id, schedule_id, action, actor_id, reason, metadata, created_at
         FROM exam_session_audit_logs
         WHERE room_id = $1
         ORDER BY created_at ASC, id ASC",
    )
    .bind(room_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}
