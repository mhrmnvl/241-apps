use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::modules::exam_sessions::domain::absence_gap::{
    evaluate_absence_gap, violation_limit_of,
};
use crate::modules::exam_sessions::domain::{ExamSession, ExamSessionStatus};
use crate::shared::policy::{ExamType, default_policy};

use super::session_patch::{
    PatchNullable, SessionPatch, lock_session_tx, update_session_with_patch,
};

fn build_gap_patch(
    cur: &ExamSession,
    counts_as_violation: bool,
    require_token: bool,
    now: Timestamp,
) -> SessionPatch {
    let vcount = cur
        .violation_count
        .saturating_add(i32::from(counts_as_violation));
    SessionPatch {
        requires_token_reentry: Some(cur.requires_token_reentry || require_token),
        locked_by_violation: Some(
            cur.locked_by_violation || vcount >= violation_limit_of(cur.policy.as_ref()),
        ),
        violation_count: Some(vcount),
        absent_since: if require_token {
            PatchNullable::Set(now)
        } else {
            PatchNullable::Keep
        },
        last_seen_at: PatchNullable::Set(now),
        ..SessionPatch::default()
    }
}

async fn record_gap_event_tx(
    conn: &mut PgConnection,
    session_id: Uuid,
    seconds: i64,
    counts_as_violation: bool,
    now: Timestamp,
) -> Result<(), AppError> {
    let cid = Uuid::new_v4().to_string();
    let detail = format!("Hilang {seconds} detik");
    sqlx::query(
        "INSERT INTO exam_session_events
         (session_id, client_id, type, is_violation, detail, occurred_at)
         VALUES ($1, $2, 'ABSENCE_GAP', $3, $4, $5)",
    )
    .bind(session_id)
    .bind(&cid)
    .bind(counts_as_violation)
    .bind(&detail)
    .bind(jiff_sqlx::Timestamp::from(now))
    .execute(conn)
    .await?;
    Ok(())
}

pub(crate) async fn heartbeat_tx(
    pool: &PgPool,
    session_id: Uuid,
    now: Timestamp,
) -> Result<Option<ExamSession>, AppError> {
    let mut tx = pool.begin().await?;
    let Some(cur) = lock_session_tx(&mut tx, session_id).await? else {
        return Ok(None);
    };
    if cur.status != ExamSessionStatus::InProgress {
        tx.commit().await?;
        return Ok(Some(cur));
    }
    let prior_gaps_i64: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM exam_session_events
         WHERE session_id = $1 AND type = 'ABSENCE_GAP'",
    )
    .bind(session_id)
    .fetch_one(&mut *tx)
    .await?;
    let policy = cur
        .policy
        .unwrap_or_else(|| default_policy(ExamType::Midterm));
    let eval = evaluate_absence_gap(
        cur.last_seen_at,
        now,
        &policy,
        usize::try_from(prior_gaps_i64).unwrap_or(0),
    );
    let patch = if eval.record {
        record_gap_event_tx(
            &mut tx,
            session_id,
            eval.seconds,
            eval.counts_as_violation,
            now,
        )
        .await?;
        build_gap_patch(&cur, eval.counts_as_violation, eval.require_token, now)
    } else {
        SessionPatch {
            last_seen_at: PatchNullable::Set(now),
            ..SessionPatch::default()
        }
    };
    let updated = update_session_with_patch(&mut tx, &cur, &patch).await?;
    tx.commit().await?;
    Ok(Some(updated))
}
