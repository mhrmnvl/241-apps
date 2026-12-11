use jiff::Timestamp;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::domain::session_times::{
    compute_suspension_minutes, shift_deadline_by,
};
use crate::modules::exam_sessions::domain::{ExamSession, ExamSessionStatus};

use super::session_patch::{SessionPatch, lock_session_tx, update_session_with_patch};

pub struct SuspensionTxOutcome {
    pub deadline: Timestamp,
    pub finalize_at: Timestamp,
    pub extra_minutes: i32,
}

const fn no_ext(cur: &ExamSession) -> SuspensionTxOutcome {
    SuspensionTxOutcome {
        deadline: cur.deadline,
        finalize_at: cur.finalize_at,
        extra_minutes: 0,
    }
}

pub async fn suspend_session_tx(
    pool: &PgPool,
    session_id: Uuid,
    client_id: &str,
    seconds: i32,
    schedule_ends_at: Option<Timestamp>,
    now: Timestamp,
) -> Result<SuspensionTxOutcome, ExamError> {
    let mut tx = pool.begin().await?;
    let cur = lock_session_tx(&mut tx, session_id)
        .await?
        .ok_or_else(|| ExamError::conflict("WINDOW_CLOSED", "Sesi ujian tidak sedang berjalan"))?;
    if cur.status != ExamSessionStatus::InProgress {
        return Err(ExamError::conflict(
            "WINDOW_CLOSED",
            "Sesi ujian tidak sedang berjalan",
        ));
    }
    let detail = format!("Ujian dijeda karena panggilan ({seconds} detik)");
    let inserted: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO exam_session_events
         (session_id, client_id, type, is_violation, detail, occurred_at)
         VALUES ($1, $2, 'CALL_SUSPENDED', FALSE, $3, $4)
         ON CONFLICT (session_id, client_id) DO NOTHING
         RETURNING id",
    )
    .bind(session_id)
    .bind(client_id)
    .bind(&detail)
    .bind(jiff_sqlx::Timestamp::from(now))
    .fetch_optional(&mut *tx)
    .await?;
    let minutes = if inserted.is_some() {
        compute_suspension_minutes(seconds, cur.extra_minutes, cur.deadline, schedule_ends_at)
    } else {
        0
    };
    if minutes == 0 {
        tx.commit().await?;
        return Ok(no_ext(&cur));
    }
    let shifted = shift_deadline_by(cur.deadline, cur.finalize_at, minutes);
    let patch = SessionPatch {
        extra_minutes: Some(cur.extra_minutes + minutes),
        deadline: Some(shifted.deadline),
        finalize_at: Some(shifted.finalize_at),
        ..SessionPatch::default()
    };
    let updated = update_session_with_patch(&mut tx, &cur, &patch).await?;
    tx.commit().await?;
    Ok(SuspensionTxOutcome {
        deadline: updated.deadline,
        finalize_at: updated.finalize_at,
        extra_minutes: minutes,
    })
}
