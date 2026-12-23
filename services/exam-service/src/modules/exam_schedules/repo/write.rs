use platform_core::error::AppError;
use jiff::Timestamp;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::exam_schedules::domain::ExamSchedule;
use crate::shared::policy::ExamType;

use super::lock_schedule_family;
use super::read::find_by_id;

pub(crate) struct NewExamSchedule {
    pub(crate) package_id: Uuid,
    pub(crate) classroom_id: Uuid,
    pub(crate) semester_id: Uuid,
    pub(crate) event_id: Option<Uuid>,
    pub(crate) starts_at: Timestamp,
    pub(crate) ends_at: Timestamp,
    pub(crate) duration_minutes: i32,
    pub(crate) min_submit_minutes: i32,
    pub(crate) exam_type: ExamType,
    pub(crate) created_by_id: Uuid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CancelOutcome {
    CancelledOk,
    NotFound,
    AlreadyCancelled,
    HasSessions,
    HasLiveMakeups,
}

pub(crate) async fn lock_package_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    package_id: Uuid,
) -> Result<bool, AppError> {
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
) -> Result<Option<ExamSchedule>, AppError> {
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
    .bind(jiff_sqlx::Timestamp::from(input.starts_at))
    .bind(jiff_sqlx::Timestamp::from(input.ends_at))
    .bind(input.duration_minutes)
    .bind(input.min_submit_minutes)
    .bind(input.exam_type.as_str())
    .bind(input.created_by_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    find_by_id(pool, schedule_id).await
}

async fn check_cancel_preconditions(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<CancelOutcome>, AppError> {
    let status: Option<String> =
        sqlx::query_scalar("SELECT status FROM exam_schedules WHERE id = $1")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;
    let Some(status) = status else {
        return Ok(Some(CancelOutcome::NotFound));
    };
    if status != "SCHEDULED" {
        return Ok(Some(CancelOutcome::AlreadyCancelled));
    }
    let has_sessions: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM exam_sessions WHERE schedule_id = $1)")
            .bind(id)
            .fetch_one(&mut **tx)
            .await?;
    if has_sessions {
        return Ok(Some(CancelOutcome::HasSessions));
    }
    let has_live_makeups: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM exam_schedules
             WHERE makeup_of_id = $1 AND status = 'SCHEDULED'
         )",
    )
    .bind(id)
    .fetch_one(&mut **tx)
    .await?;
    if has_live_makeups {
        return Ok(Some(CancelOutcome::HasLiveMakeups));
    }
    Ok(None)
}

pub(crate) async fn cancel(pool: &PgPool, id: Uuid) -> Result<CancelOutcome, AppError> {
    let mut tx = pool.begin().await?;
    let family_id: Option<Uuid> =
        sqlx::query_scalar("SELECT COALESCE(makeup_of_id, id) FROM exam_schedules WHERE id = $1")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some(original_id) = family_id else {
        tx.rollback().await?;
        return Ok(CancelOutcome::NotFound);
    };
    lock_schedule_family(&mut tx, original_id).await?;
    if let Some(outcome) = check_cancel_preconditions(&mut tx, id).await? {
        tx.rollback().await?;
        return Ok(outcome);
    }
    let res = sqlx::query(
        "UPDATE exam_schedules
         SET status = 'CANCELLED', updated_at = NOW()
         WHERE id = $1
           AND status = 'SCHEDULED'
           AND NOT EXISTS (SELECT 1 FROM exam_sessions es WHERE es.schedule_id = exam_schedules.id)",
    )
    .bind(id)
    .execute(&mut *tx)
    .await?;
    if res.rows_affected() > 0 {
        tx.commit().await?;
        return Ok(CancelOutcome::CancelledOk);
    }
    let has_sessions: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM exam_sessions WHERE schedule_id = $1)")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
    tx.rollback().await?;
    Ok(if has_sessions {
        CancelOutcome::HasSessions
    } else {
        CancelOutcome::AlreadyCancelled
    })
}

pub(crate) async fn rotate_token(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ExamSchedule>, AppError> {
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
