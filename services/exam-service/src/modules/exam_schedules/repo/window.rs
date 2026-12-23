use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::exam_schedules::domain::ExamSchedule;
use crate::shared::policy::ExamType;

use super::lock_schedule_family;
use super::read::find_by_id;

pub(crate) struct ScheduleWindowFields {
    pub(crate) starts_at: Timestamp,
    pub(crate) ends_at: Timestamp,
    pub(crate) duration_minutes: i32,
    pub(crate) min_submit_minutes: i32,
    pub(crate) exam_type: ExamType,
    pub(crate) event_id: Option<Uuid>,
}

#[derive(Debug)]
pub(crate) enum UpdateWindowOutcome {
    Updated(Box<ExamSchedule>),
    NotFound,
    Cancelled,
    HasSessionsExtendOnly,
    MakeupTypeMismatch,
    MakeupStartsBeforeOriginal,
    OriginalOverlapsMakeup,
}

#[derive(FromRow)]
struct LockedScheduleState {
    status: String,
    kind: String,
    exam_type: String,
    makeup_of_id: Option<Uuid>,
}

async fn check_makeup_bounds_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    state: &LockedScheduleState,
    fields: &ScheduleWindowFields,
) -> Result<Option<UpdateWindowOutcome>, AppError> {
    if state.kind == "MAKEUP"
        && let Some(orig_id) = state.makeup_of_id
    {
        if fields.exam_type.as_str() != state.exam_type {
            return Ok(Some(UpdateWindowOutcome::MakeupTypeMismatch));
        }
        let orig_ends_at: Option<jiff_sqlx::Timestamp> =
            sqlx::query_scalar("SELECT ends_at FROM exam_schedules WHERE id = $1")
                .bind(orig_id)
                .fetch_optional(&mut **tx)
                .await?;
        if orig_ends_at.is_some_and(|ends| fields.starts_at < ends.to_jiff()) {
            return Ok(Some(UpdateWindowOutcome::MakeupStartsBeforeOriginal));
        }
        return Ok(None);
    }
    let min_makeup_start: Option<jiff_sqlx::Timestamp> = sqlx::query_scalar(
        "SELECT MIN(starts_at)
         FROM exam_schedules
         WHERE kind = 'MAKEUP' AND makeup_of_id = $1 AND status = 'SCHEDULED'",
    )
    .bind(id)
    .fetch_one(&mut **tx)
    .await?;
    if min_makeup_start.is_some_and(|mk_start| fields.ends_at > mk_start.to_jiff()) {
        return Ok(Some(UpdateWindowOutcome::OriginalOverlapsMakeup));
    }
    Ok(None)
}

async fn execute_window_update(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    fields: &ScheduleWindowFields,
) -> Result<Option<Uuid>, AppError> {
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
    .bind(jiff_sqlx::Timestamp::from(fields.starts_at))
    .bind(jiff_sqlx::Timestamp::from(fields.ends_at))
    .bind(fields.duration_minutes)
    .bind(fields.min_submit_minutes)
    .bind(fields.exam_type.as_str())
    .bind(fields.event_id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(updated)
}

pub(crate) async fn update_window(
    pool: &PgPool,
    id: Uuid,
    fields: &ScheduleWindowFields,
) -> Result<UpdateWindowOutcome, AppError> {
    let mut tx = pool.begin().await?;
    let family_id: Option<Uuid> =
        sqlx::query_scalar("SELECT COALESCE(makeup_of_id, id) FROM exam_schedules WHERE id = $1")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some(original_id) = family_id else {
        tx.rollback().await?;
        return Ok(UpdateWindowOutcome::NotFound);
    };
    lock_schedule_family(&mut tx, original_id).await?;
    let state: Option<LockedScheduleState> = sqlx::query_as(
        "SELECT status, kind, type AS exam_type, makeup_of_id FROM exam_schedules WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(state) = state else {
        tx.rollback().await?;
        return Ok(UpdateWindowOutcome::NotFound);
    };
    if state.status != "SCHEDULED" {
        tx.rollback().await?;
        return Ok(UpdateWindowOutcome::Cancelled);
    }
    if let Some(rejection) = check_makeup_bounds_in_tx(&mut tx, id, &state, fields).await? {
        tx.rollback().await?;
        return Ok(rejection);
    }
    let Some(updated_id) = execute_window_update(&mut tx, id, fields).await? else {
        let has_sessions: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM exam_sessions WHERE schedule_id = $1)",
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
        tx.rollback().await?;
        return Ok(if has_sessions {
            UpdateWindowOutcome::HasSessionsExtendOnly
        } else {
            UpdateWindowOutcome::Cancelled
        });
    };
    tx.commit().await?;
    match find_by_id(pool, updated_id).await? {
        Some(sched) => Ok(UpdateWindowOutcome::Updated(Box::new(sched))),
        None => Ok(UpdateWindowOutcome::NotFound),
    }
}
