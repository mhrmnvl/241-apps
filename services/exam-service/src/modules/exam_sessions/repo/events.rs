use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::domain::{
    ExamSessionAuditLog, ExamSessionEvent, NewExamSessionEvent, SessionAuditAction,
    SessionEventType,
};

#[derive(FromRow)]
struct EventRow {
    id: Uuid,
    session_id: Uuid,
    client_id: String,
    #[sqlx(rename = "type")]
    event_type: String,
    is_violation: bool,
    detail: Option<String>,
    occurred_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
}

impl TryFrom<EventRow> for ExamSessionEvent {
    type Error = ExamError;

    fn try_from(r: EventRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: r.id,
            session_id: r.session_id,
            client_id: r.client_id,
            event_type: SessionEventType::from_str(&r.event_type)?,
            is_violation: r.is_violation,
            detail: r.detail,
            occurred_at: r.occurred_at,
            created_at: r.created_at,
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
    created_at: DateTime<Utc>,
}

impl TryFrom<AuditRow> for ExamSessionAuditLog {
    type Error = ExamError;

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
            created_at: r.created_at,
        })
    }
}

pub async fn record_session_events(
    pool: &PgPool,
    session_id: Uuid,
    events: &[NewExamSessionEvent],
) -> Result<Vec<ExamSessionEvent>, ExamError> {
    if events.is_empty() {
        return Ok(Vec::new());
    }
    let client_ids: Vec<&str> = events.iter().map(|e| e.client_id.as_str()).collect();
    let types: Vec<&str> = events.iter().map(|e| e.event_type.as_str()).collect();
    let violations: Vec<bool> = events.iter().map(|e| e.is_violation).collect();
    let details: Vec<Option<&str>> = events.iter().map(|e| e.detail.as_deref()).collect();
    let occurred: Vec<DateTime<Utc>> = events.iter().map(|e| e.occurred_at).collect();
    sqlx::query(
        "INSERT INTO exam_session_events
         (session_id, client_id, type, is_violation, detail, occurred_at)
         SELECT $1, u.client_id, u.event_type, u.is_violation, u.detail, u.occurred_at
         FROM UNNEST($2::text[], $3::text[], $4::bool[], $5::text[], $6::timestamptz[])
              AS u(client_id, event_type, is_violation, detail, occurred_at)
         ON CONFLICT (session_id, client_id) DO NOTHING",
    )
    .bind(session_id)
    .bind(&client_ids)
    .bind(&types)
    .bind(&violations)
    .bind(&details)
    .bind(&occurred)
    .execute(pool)
    .await?;

    let rows: Vec<EventRow> = sqlx::query_as(
        "SELECT id, session_id, client_id, type, is_violation, detail, occurred_at, created_at
         FROM exam_session_events
         WHERE session_id = $1 AND client_id = ANY($2)
         ORDER BY occurred_at ASC, id ASC",
    )
    .bind(session_id)
    .bind(&client_ids)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}

pub async fn list_session_events(
    pool: &PgPool,
    session_id: Uuid,
) -> Result<Vec<ExamSessionEvent>, ExamError> {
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

pub async fn list_audit_logs_by_session(
    pool: &PgPool,
    session_id: Uuid,
) -> Result<Vec<ExamSessionAuditLog>, ExamError> {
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
