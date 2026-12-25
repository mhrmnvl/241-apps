use std::str::FromStr;

use platform_core::error::AppError;
use serde_json::Value;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::exam_sessions::domain::{
    ExamSessionAuditLog, ExamSessionEvent, SessionAuditAction, SessionEventType,
};

#[derive(FromRow)]
pub(super) struct EventRow {
    pub id: Uuid,
    pub session_id: Uuid,
    pub client_id: String,
    #[sqlx(rename = "type")]
    pub event_type: String,
    pub is_violation: bool,
    pub detail: Option<String>,
    pub occurred_at: jiff_sqlx::Timestamp,
    pub created_at: jiff_sqlx::Timestamp,
}

impl TryFrom<EventRow> for ExamSessionEvent {
    type Error = AppError;

    fn try_from(r: EventRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: r.id,
            session_id: r.session_id,
            client_id: r.client_id,
            event_type: SessionEventType::from_str(&r.event_type)?,
            is_violation: r.is_violation,
            detail: r.detail,
            occurred_at: r.occurred_at.to_jiff(),
            created_at: r.created_at.to_jiff(),
        })
    }
}

#[derive(FromRow)]
struct AuditRow {
    id: Uuid,
    session_id: Option<Uuid>,
    room_id: Option<Uuid>,
    schedule_id: Option<Uuid>,
    action: String,
    actor_id: Uuid,
    reason: String,
    metadata: Value,
    created_at: jiff_sqlx::Timestamp,
}

impl TryFrom<AuditRow> for ExamSessionAuditLog {
    type Error = AppError;

    fn try_from(r: AuditRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: r.id,
            session_id: r.session_id,
            room_id: r.room_id,
            schedule_id: r.schedule_id,
            action: SessionAuditAction::from_str(&r.action)?,
            actor_id: r.actor_id,
            reason: r.reason,
            metadata: r.metadata,
            created_at: r.created_at.to_jiff(),
        })
    }
}

pub(crate) async fn list_session_events(
    pool: &PgPool,
    session_id: Uuid,
) -> Result<Vec<ExamSessionEvent>, AppError> {
    let rows: Vec<EventRow> = sqlx::query_as(
        "SELECT id, session_id, client_id, type, is_violation, detail, occurred_at, created_at
         FROM exam_session_events
         WHERE session_id = $1
         ORDER BY occurred_at ASC, id ASC",
    )
    .bind(session_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}

pub(crate) async fn list_audit_logs_by_session(
    pool: &PgPool,
    session_id: Uuid,
) -> Result<Vec<ExamSessionAuditLog>, AppError> {
    let rows: Vec<AuditRow> = sqlx::query_as(
        "SELECT id, session_id, room_id, schedule_id, action, actor_id, reason, metadata, created_at
         FROM exam_session_audit_logs
         WHERE session_id = $1
         ORDER BY created_at ASC, id ASC",
    )
    .bind(session_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}
