use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::exam_sessions::domain::{ExamClient, ExamSession};
use crate::shared::policy::ExamPolicy;

pub(crate) use super::session_queries::{
    StudentSeatInfo, find_due_ids, find_event_names_by_ids, find_in_progress_ids_by_activity,
    find_page_by_schedule, find_seat_with_room, list_by_student_and_schedules,
};
use super::{SESSION_COLS, SessionRow, is_pg_unique_violation};

pub(crate) struct NewExamSession {
    pub schedule_id: Uuid,
    pub student_id: Uuid,
    pub user_id: Uuid,
    pub device_id: String,
    pub enrollment_id: Uuid,
    pub shuffle_seed: String,
    pub started_at: Timestamp,
    pub deadline: Timestamp,
    pub finalize_at: Timestamp,
    pub room_id: Option<Uuid>,
    pub seat_number: Option<i32>,
    pub client: ExamClient,
    pub allow_late_entry: bool,
    pub policy: ExamPolicy,
}

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<ExamSession>, AppError> {
    let sql = format!("SELECT {SESSION_COLS} FROM exam_sessions WHERE id = $1");
    let row: Option<SessionRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.map(TryInto::try_into).transpose()
}

pub(crate) async fn find_by_schedule_and_student(
    pool: &PgPool,
    schedule_id: Uuid,
    student_id: Uuid,
) -> Result<Option<ExamSession>, AppError> {
    let sql = format!(
        "SELECT {SESSION_COLS} FROM exam_sessions WHERE schedule_id = $1 AND student_id = $2"
    );
    let row: Option<SessionRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(schedule_id)
        .bind(student_id)
        .fetch_optional(pool)
        .await?;
    row.map(TryInto::try_into).transpose()
}

pub(crate) async fn create_initial(
    pool: &PgPool,
    input: &NewExamSession,
) -> Result<Option<ExamSession>, AppError> {
    let policy_val =
        serde_json::to_value(input.policy).map_err(|e| AppError::internal(e.to_string()))?;
    let sql = format!(
        "INSERT INTO exam_sessions
         (schedule_id, student_id, user_id, device_id, enrollment_id, shuffle_seed, started_at,
          deadline, finalize_at, room_id, seat_number, client, allow_late_entry, policy)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
         RETURNING {SESSION_COLS}"
    );
    let res: Result<SessionRow, sqlx::Error> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(input.schedule_id)
        .bind(input.student_id)
        .bind(input.user_id)
        .bind(&input.device_id)
        .bind(input.enrollment_id)
        .bind(&input.shuffle_seed)
        .bind(jiff_sqlx::Timestamp::from(input.started_at))
        .bind(jiff_sqlx::Timestamp::from(input.deadline))
        .bind(jiff_sqlx::Timestamp::from(input.finalize_at))
        .bind(input.room_id)
        .bind(input.seat_number)
        .bind(input.client.as_str())
        .bind(input.allow_late_entry)
        .bind(policy_val)
        .fetch_one(pool)
        .await;
    match res {
        Ok(row) => Ok(Some(row.try_into()?)),
        Err(err) if is_pg_unique_violation(&err) => Ok(None),
        Err(err) => Err(AppError::from(err)),
    }
}

pub(crate) async fn record_violations(pool: &PgPool, id: Uuid, count: i32) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE exam_sessions
         SET violation_count = $2, updated_at = now()
         WHERE id = $1 AND status = 'IN_PROGRESS' AND violation_count < $2",
    )
    .bind(id)
    .bind(count)
    .execute(pool)
    .await?;
    Ok(())
}
