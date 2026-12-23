use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::exam_schedules::domain::NewParticipant;

use super::lock_schedule_family;
use super::makeups::{assert_no_live_makeup_clash, insert_participants};

#[derive(FromRow)]
struct MakeupLivenessRow {
    status: String,
    is_past: bool,
}

async fn assert_makeup_and_original_live(
    tx: &mut Transaction<'_, Postgres>,
    makeup_id: Uuid,
    original_id: Uuid,
) -> Result<(), AppError> {
    let makeup: Option<MakeupLivenessRow> = sqlx::query_as(
        "SELECT status, (ends_at <= NOW()) AS is_past FROM exam_schedules WHERE id = $1",
    )
    .bind(makeup_id)
    .fetch_optional(&mut **tx)
    .await?;
    let Some(mk) = makeup else {
        return Err(AppError::not_found("EXAM_SCHEDULE_NOT_FOUND"));
    };
    if mk.status != "SCHEDULED" {
        return Err(AppError::conflict("SCHEDULE_CANCELLED"));
    }
    if mk.is_past {
        return Err(AppError::bad_request("EXAM_WINDOW_PASSED"));
    }
    let orig_status: Option<String> =
        sqlx::query_scalar("SELECT status FROM exam_schedules WHERE id = $1")
            .bind(original_id)
            .fetch_optional(&mut **tx)
            .await?;
    match orig_status.as_deref() {
        None => Err(AppError::not_found("EXAM_SCHEDULE_NOT_FOUND")),
        Some("SCHEDULED") => Ok(()),
        Some(_) => Err(AppError::conflict("ORIGINAL_EXAM_CANCELLED")),
    }
}

pub(crate) async fn add_participants(
    pool: &PgPool,
    schedule_id: Uuid,
    rows: &[NewParticipant],
    added_by_id: Uuid,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let makeup_of_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT makeup_of_id FROM exam_schedules WHERE id = $1 AND kind = 'MAKEUP'",
    )
    .bind(schedule_id)
    .fetch_optional(&mut *tx)
    .await?
    .flatten();
    let Some(original_id) = makeup_of_id else {
        tx.rollback().await?;
        return Err(AppError::bad_request("ONLY_MAKEUPS_HAVE_PARTICIPANTS"));
    };
    lock_schedule_family(&mut tx, original_id).await?;
    assert_makeup_and_original_live(&mut tx, schedule_id, original_id).await?;
    let student_ids: Vec<Uuid> = rows.iter().map(|r| r.student_id).collect();
    assert_no_live_makeup_clash(&mut tx, original_id, &student_ids).await?;
    insert_participants(&mut tx, schedule_id, rows, added_by_id).await?;
    tx.commit().await?;
    Ok(())
}
