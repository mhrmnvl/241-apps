use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::ExamError;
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
) -> Result<(), ExamError> {
    let makeup: Option<MakeupLivenessRow> = sqlx::query_as(
        "SELECT status, (ends_at <= NOW()) AS is_past FROM exam_schedules WHERE id = $1",
    )
    .bind(makeup_id)
    .fetch_optional(&mut **tx)
    .await?;
    let Some(mk) = makeup else {
        return Err(ExamError::not_found("Jadwal tidak ditemukan"));
    };
    if mk.status != "SCHEDULED" {
        return Err(ExamError::conflict(
            "SCHEDULE_CANCELLED",
            "Jadwal ujian sudah dibatalkan",
        ));
    }
    if mk.is_past {
        return Err(ExamError::bad_request("Jendela ujian sudah lewat"));
    }
    let orig_status: Option<String> =
        sqlx::query_scalar("SELECT status FROM exam_schedules WHERE id = $1")
            .bind(original_id)
            .fetch_optional(&mut **tx)
            .await?;
    match orig_status.as_deref() {
        None => Err(ExamError::not_found("Jadwal tidak ditemukan")),
        Some("SCHEDULED") => Ok(()),
        Some(_) => Err(ExamError::conflict(
            "SCHEDULE_CANCELLED",
            "Ujian utama sudah dibatalkan",
        )),
    }
}

pub(crate) async fn add_participants(
    pool: &PgPool,
    schedule_id: Uuid,
    rows: &[NewParticipant],
    added_by_id: Uuid,
) -> Result<(), ExamError> {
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
        return Err(ExamError::bad_request(
            "Hanya jadwal susulan yang punya peserta",
        ));
    };
    lock_schedule_family(&mut tx, original_id).await?;
    assert_makeup_and_original_live(&mut tx, schedule_id, original_id).await?;
    let student_ids: Vec<Uuid> = rows.iter().map(|r| r.student_id).collect();
    assert_no_live_makeup_clash(&mut tx, original_id, &student_ids).await?;
    insert_participants(&mut tx, schedule_id, rows, added_by_id).await?;
    tx.commit().await?;
    Ok(())
}
