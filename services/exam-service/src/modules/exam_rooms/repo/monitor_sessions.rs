use std::collections::HashMap;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::ExamSessionStatus;
use crate::modules::exam_rooms::domain::monitor::{MonitorSessionRecord, SessionEventSummary};

#[derive(sqlx::FromRow)]
struct MonitorSessionRow {
    id: Uuid,
    schedule_id: Uuid,
    student_id: Uuid,
    status: String,
    started_at: DateTime<Utc>,
    deadline: DateTime<Utc>,
    submitted_at: Option<DateTime<Utc>>,
    extra_minutes: i32,
    synced_answer_count: i32,
    unsynced_count: i32,
    last_seen_at: Option<DateTime<Utc>>,
    last_battery_level: Option<i32>,
    is_charging: Option<bool>,
    dnd_granted: Option<bool>,
    lock_task_active: Option<bool>,
    battery_unrestricted: Option<bool>,
    kiosk_mode: String,
    client: String,
    violation_count: i32,
    locked_by_violation: bool,
    requires_token_reentry: bool,
}

impl TryFrom<MonitorSessionRow> for MonitorSessionRecord {
    type Error = ExamError;

    fn try_from(r: MonitorSessionRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: r.id,
            schedule_id: r.schedule_id,
            student_id: r.student_id,
            status: ExamSessionStatus::from_str(&r.status)?,
            started_at: r.started_at,
            deadline: r.deadline,
            submitted_at: r.submitted_at,
            extra_minutes: r.extra_minutes,
            synced_answer_count: r.synced_answer_count,
            unsynced_count: r.unsynced_count,
            last_seen_at: r.last_seen_at,
            last_battery_level: r.last_battery_level,
            is_charging: r.is_charging,
            dnd_granted: r.dnd_granted,
            lock_task_active: r.lock_task_active,
            battery_unrestricted: r.battery_unrestricted,
            kiosk_mode: r.kiosk_mode,
            client: r.client,
            violation_count: r.violation_count,
            locked_by_violation: r.locked_by_violation,
            requires_token_reentry: r.requires_token_reentry,
        })
    }
}

#[derive(sqlx::FromRow)]
struct LatestEventRow {
    session_id: Uuid,
    event_type: String,
    occurred_at: DateTime<Utc>,
    detail: Option<String>,
}

pub(crate) async fn list_sessions_by_room(
    pool: &PgPool,
    room_id: Uuid,
) -> Result<Vec<MonitorSessionRecord>, ExamError> {
    let rows: Vec<MonitorSessionRow> = sqlx::query_as(
        "SELECT id, schedule_id, student_id, status, started_at, deadline, submitted_at,
                extra_minutes, synced_answer_count, unsynced_count, last_seen_at,
                last_battery_level, is_charging, dnd_granted, lock_task_active,
                battery_unrestricted, kiosk_mode, client, violation_count,
                locked_by_violation, requires_token_reentry
         FROM exam_sessions WHERE room_id = $1 ORDER BY started_at ASC, id ASC",
    )
    .bind(room_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}

pub(crate) async fn session_exists_for_schedule_student(
    pool: &PgPool,
    schedule_id: Uuid,
    student_id: Uuid,
) -> Result<bool, ExamError> {
    let found: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM exam_sessions WHERE schedule_id = $1 AND student_id = $2",
    )
    .bind(schedule_id)
    .bind(student_id)
    .fetch_optional(pool)
    .await?;
    Ok(found.is_some())
}

pub(crate) async fn find_session_room_id(
    pool: &PgPool,
    session_id: Uuid,
) -> Result<Option<Option<Uuid>>, ExamError> {
    let row: Option<(Option<Uuid>,)> =
        sqlx::query_as("SELECT room_id FROM exam_sessions WHERE id = $1")
            .bind(session_id)
            .fetch_optional(pool)
            .await?;
    Ok(row.map(|(rid,)| rid))
}

pub(crate) async fn list_latest_session_events(
    pool: &PgPool,
    session_ids: &[Uuid],
) -> Result<HashMap<Uuid, SessionEventSummary>, ExamError> {
    if session_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<LatestEventRow> = sqlx::query_as(
        "SELECT DISTINCT ON (session_id)
                session_id, type AS event_type, occurred_at, detail
         FROM exam_session_events
         WHERE session_id = ANY($1)
         ORDER BY session_id, occurred_at DESC, id DESC",
    )
    .bind(session_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            (
                r.session_id,
                SessionEventSummary {
                    session_id: r.session_id,
                    event_type: r.event_type,
                    occurred_at: r.occurred_at,
                    detail: r.detail,
                },
            )
        })
        .collect())
}
