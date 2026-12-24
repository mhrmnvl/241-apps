use std::collections::HashMap;
use std::str::FromStr;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::exam_grading::domain::{ScheduleSessionCounts, ScorePublicationStatus};
use crate::modules::exam_sessions::{
    ExamAnswerRecord, ExamSession, ExamSessionStatus, session_status_str,
};

use super::{ANSWER_COLS, AnswerRow, SESSION_COLS, SessionRow};

pub(crate) async fn find_session_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ExamSession>, AppError> {
    let sql = format!("SELECT {SESSION_COLS} FROM exam_sessions WHERE id = $1");
    let row: Option<SessionRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.map(TryInto::try_into).transpose()
}

pub(crate) async fn counts_by_schedule(
    pool: &PgPool,
    schedule_ids: &[Uuid],
) -> Result<HashMap<Uuid, ScheduleSessionCounts>, AppError> {
    if schedule_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(Uuid, String, i64)> = sqlx::query_as(
        "SELECT schedule_id, status, COUNT(*)
         FROM exam_sessions
         WHERE schedule_id = ANY($1)
         GROUP BY schedule_id, status",
    )
    .bind(schedule_ids)
    .fetch_all(pool)
    .await?;
    let mut counts: HashMap<Uuid, ScheduleSessionCounts> = HashMap::new();
    for (schedule_id, status, count) in rows {
        let entry = counts.entry(schedule_id).or_default();
        entry.sessions += count;
        if status == "GRADED" {
            entry.graded += count;
        }
        if status == "SUBMITTED" || status == "EXPIRED" {
            entry.awaiting_grading += count;
        }
    }
    Ok(counts)
}

const CURRENT_SESSIONS: &str = "FROM exam_sessions s
         WHERE s.schedule_id = ANY($1)
           AND ($2::text IS NULL OR s.status = $2)
           AND (s.schedule_id <> $3 OR NOT EXISTS (
             SELECT 1 FROM exam_sessions makeup
             WHERE makeup.schedule_id = ANY($1)
               AND makeup.schedule_id <> $3
               AND makeup.student_id = s.student_id
           ))";

pub(crate) async fn find_current_sessions(
    pool: &PgPool,
    schedule_id: Uuid,
    makeup_ids: &[Uuid],
    status: Option<ExamSessionStatus>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<ExamSession>, i64), AppError> {
    let schedule_ids = [&[schedule_id], makeup_ids].concat();
    let status_str = status.map(session_status_str);
    let count = format!("SELECT COUNT(*) {CURRENT_SESSIONS}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count))
        .bind(&schedule_ids)
        .bind(status_str)
        .bind(schedule_id)
        .fetch_one(pool)
        .await?;
    let sql = format!(
        "SELECT {SESSION_COLS} {CURRENT_SESSIONS}
         ORDER BY started_at ASC, id ASC
         LIMIT $4 OFFSET $5"
    );
    let rows: Vec<SessionRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(&schedule_ids)
        .bind(status_str)
        .bind(schedule_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    let sessions = rows
        .into_iter()
        .map(TryInto::try_into)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((sessions, total))
}

pub(crate) async fn list_by_schedule_statuses(
    pool: &PgPool,
    schedule_id: Uuid,
    statuses: &[&str],
) -> Result<Vec<ExamSession>, AppError> {
    if statuses.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "SELECT {SESSION_COLS}
         FROM exam_sessions
         WHERE schedule_id = $1 AND status = ANY($2)
         ORDER BY started_at ASC, id ASC"
    );
    let rows: Vec<SessionRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(schedule_id)
        .bind(statuses)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}

pub(crate) async fn list_answers(
    pool: &PgPool,
    session_id: Uuid,
) -> Result<Vec<ExamAnswerRecord>, AppError> {
    let sql = format!(
        "SELECT {ANSWER_COLS}
         FROM exam_answers
         WHERE session_id = $1
         ORDER BY created_at ASC, id ASC"
    );
    let rows: Vec<AnswerRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(session_id)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}

pub(crate) async fn list_answers_by_session_ids(
    pool: &PgPool,
    session_ids: &[Uuid],
) -> Result<Vec<ExamAnswerRecord>, AppError> {
    if session_ids.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "SELECT {ANSWER_COLS}
         FROM exam_answers
         WHERE session_id = ANY($1)
         ORDER BY created_at ASC, id ASC"
    );
    let rows: Vec<AnswerRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(session_ids)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}

pub(crate) async fn publication_statuses(
    pool: &PgPool,
    session_ids: &[Uuid],
) -> Result<HashMap<Uuid, ScorePublicationStatus>, AppError> {
    if session_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT session_id, status
         FROM score_publications
         WHERE session_id = ANY($1)",
    )
    .bind(session_ids)
    .fetch_all(pool)
    .await?;
    let mut out = HashMap::with_capacity(rows.len());
    for (sid, raw) in rows {
        out.insert(sid, ScorePublicationStatus::from_str(&raw)?);
    }
    Ok(out)
}
