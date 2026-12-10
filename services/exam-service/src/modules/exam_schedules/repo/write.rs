use chrono::{DateTime, Utc};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_schedules::domain::ExamSchedule;
use crate::shared::policy::ExamType;

use super::read::find_by_id;

pub(crate) struct NewExamSchedule {
    pub(crate) package_id: Uuid,
    pub(crate) classroom_id: Uuid,
    pub(crate) semester_id: Uuid,
    pub(crate) event_id: Option<Uuid>,
    pub(crate) starts_at: DateTime<Utc>,
    pub(crate) ends_at: DateTime<Utc>,
    pub(crate) duration_minutes: i32,
    pub(crate) min_submit_minutes: i32,
    pub(crate) exam_type: ExamType,
    pub(crate) created_by_id: Uuid,
}

pub(crate) struct ScheduleWindowFields {
    pub(crate) starts_at: DateTime<Utc>,
    pub(crate) ends_at: DateTime<Utc>,
    pub(crate) duration_minutes: i32,
    pub(crate) min_submit_minutes: i32,
    pub(crate) exam_type: ExamType,
    pub(crate) event_id: Option<Uuid>,
}

pub(crate) async fn lock_package_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    package_id: Uuid,
) -> Result<bool, ExamError> {
    sqlx::query(
        "UPDATE exam_packages
         SET status = 'LOCKED', locked_at = NOW(), updated_at = NOW()
         WHERE id = $1 AND status = 'APPROVED' AND deleted_at IS NULL",
    )
    .bind(package_id)
    .execute(&mut **tx)
    .await?;
    let locked: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM exam_packages WHERE id = $1 AND status = 'LOCKED' AND deleted_at IS NULL",
    )
    .bind(package_id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(locked.is_some())
}

pub(crate) async fn create_and_lock_package(
    pool: &PgPool,
    input: &NewExamSchedule,
) -> Result<Option<ExamSchedule>, ExamError> {
    let mut tx = pool.begin().await?;
    if !lock_package_in_tx(&mut tx, input.package_id).await? {
        tx.rollback().await?;
        return Ok(None);
    }
    let schedule_id: Uuid = sqlx::query_scalar(
        "INSERT INTO exam_schedules
         (package_id, delivery_mode, classroom_id, semester_id, event_id,
          starts_at, ends_at, duration_minutes, min_submit_minutes, type, kind, created_by_id)
         VALUES ($1, 'ONLINE', $2, $3, $4, $5, $6, $7, $8, $9, 'REGULAR', $10)
         RETURNING id",
    )
    .bind(input.package_id)
    .bind(input.classroom_id)
    .bind(input.semester_id)
    .bind(input.event_id)
    .bind(input.starts_at)
    .bind(input.ends_at)
    .bind(input.duration_minutes)
    .bind(input.min_submit_minutes)
    .bind(input.exam_type.as_str())
    .bind(input.created_by_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    find_by_id(pool, schedule_id).await
}

pub(crate) async fn update_window(
    pool: &PgPool,
    id: Uuid,
    fields: &ScheduleWindowFields,
) -> Result<Option<ExamSchedule>, ExamError> {
    let updated: Option<Uuid> = sqlx::query_scalar(
        "UPDATE exam_schedules
         SET starts_at = $2,
             ends_at = $3,
             duration_minutes = $4,
             min_submit_minutes = $5,
             type = $6,
             event_id = $7,
             updated_at = NOW()
         WHERE id = $1
           AND status = 'SCHEDULED'
           AND (
               NOT EXISTS (SELECT 1 FROM exam_sessions es WHERE es.schedule_id = exam_schedules.id)
               OR (
                   starts_at = $2
                   AND duration_minutes = $4
                   AND type = $6
                   AND event_id IS NOT DISTINCT FROM $7
                   AND ends_at <= $3
               )
           )
         RETURNING id",
    )
    .bind(id)
    .bind(fields.starts_at)
    .bind(fields.ends_at)
    .bind(fields.duration_minutes)
    .bind(fields.min_submit_minutes)
    .bind(fields.exam_type.as_str())
    .bind(fields.event_id)
    .fetch_optional(pool)
    .await?;
    match updated {
        Some(sched_id) => find_by_id(pool, sched_id).await,
        None => Ok(None),
    }
}

pub(crate) async fn cancel(pool: &PgPool, id: Uuid) -> Result<bool, ExamError> {
    let res = sqlx::query(
        "UPDATE exam_schedules
         SET status = 'CANCELLED', updated_at = NOW()
         WHERE id = $1
           AND status = 'SCHEDULED'
           AND NOT EXISTS (SELECT 1 FROM exam_sessions es WHERE es.schedule_id = exam_schedules.id)",
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() > 0)
}

pub(crate) async fn rotate_token(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ExamSchedule>, ExamError> {
    let updated: Option<Uuid> = sqlx::query_scalar(
        "UPDATE exam_schedules
         SET token_rotation = token_rotation + 1, updated_at = NOW()
         WHERE id = $1 AND status = 'SCHEDULED'
         RETURNING id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    match updated {
        Some(sched_id) => find_by_id(pool, sched_id).await,
        None => Ok(None),
    }
}
