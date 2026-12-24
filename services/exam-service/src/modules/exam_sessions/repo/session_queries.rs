use std::collections::HashMap;

use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::exam_sessions::domain::ExamSession;

use super::{SESSION_COLS, SessionRow};

#[derive(Debug, Clone, FromRow)]
pub(crate) struct StudentSeatInfo {
    pub room_name: String,
    pub seat_number: i32,
}

pub(crate) async fn list_by_student_and_schedules(
    pool: &PgPool,
    student_id: Uuid,
    schedule_ids: &[Uuid],
) -> Result<Vec<ExamSession>, AppError> {
    if schedule_ids.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "SELECT {SESSION_COLS} FROM exam_sessions
         WHERE student_id = $1 AND schedule_id = ANY($2)"
    );
    let rows: Vec<SessionRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(student_id)
        .bind(schedule_ids)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}

pub(crate) async fn find_page_by_schedule(
    pool: &PgPool,
    schedule_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<(Vec<ExamSession>, i64), AppError> {
    let sql = format!(
        "SELECT {SESSION_COLS} FROM exam_sessions
         WHERE schedule_id = $1
         ORDER BY started_at ASC, id ASC
         LIMIT $2 OFFSET $3"
    );
    let rows: Vec<SessionRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(schedule_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    let total: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM exam_sessions WHERE schedule_id = $1")
            .bind(schedule_id)
            .fetch_one(pool)
            .await?;
    let sessions = rows
        .into_iter()
        .map(TryInto::try_into)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((sessions, total))
}

pub(crate) async fn find_due_ids(
    pool: &PgPool,
    now: Timestamp,
    limit: i64,
    exclude_ids: &[Uuid],
) -> Result<Vec<Uuid>, AppError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM exam_sessions
         WHERE status = 'IN_PROGRESS'
           AND finalize_at <= $1
           AND NOT (id = ANY($2))
         ORDER BY finalize_at ASC, id ASC
         LIMIT $3",
    )
    .bind(jiff_sqlx::Timestamp::from(now))
    .bind(exclude_ids)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(ids)
}

pub(crate) async fn find_in_progress_ids_by_activity(
    pool: &PgPool,
    activity_id: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT s.id
         FROM exam_sessions s
         JOIN exam_schedules sc ON sc.id = s.schedule_id
         WHERE s.status = 'IN_PROGRESS'
           AND sc.activity_id = $1
           AND sc.kind = 'REGULAR'
         ORDER BY s.id ASC",
    )
    .bind(activity_id)
    .fetch_all(pool)
    .await?;
    Ok(ids)
}

pub(crate) async fn find_seat_with_room(
    pool: &PgPool,
    event_id: Uuid,
    student_id: Uuid,
) -> Result<Option<StudentSeatInfo>, AppError> {
    let row: Option<StudentSeatInfo> = sqlx::query_as(
        "SELECT r.name AS room_name, s.seat_number
         FROM exam_room_seats s
         JOIN exam_rooms r ON r.id = s.room_id
         WHERE s.event_id = $1 AND s.student_id = $2",
    )
    .bind(event_id)
    .bind(student_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub(crate) async fn find_event_names_by_ids(
    pool: &PgPool,
    event_ids: &[Uuid],
) -> Result<HashMap<Uuid, String>, AppError> {
    if event_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(Uuid, String)> =
        sqlx::query_as("SELECT id, name FROM exam_events WHERE id = ANY($1)")
            .bind(event_ids)
            .fetch_all(pool)
            .await?;
    Ok(rows.into_iter().collect())
}
