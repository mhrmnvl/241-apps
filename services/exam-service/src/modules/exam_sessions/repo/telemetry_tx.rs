use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::modules::exam_sessions::domain::absence_gap::violation_limit_of;
use crate::modules::exam_sessions::domain::{
    ExamSession, ExamSessionEvent, ExamSessionStatus, NewExamSessionEvent, SessionEventType,
};

use super::events::EventRow;
use super::session_patch::{
    PatchNullable, SessionPatch, lock_session_tx, update_session_with_patch,
};

async fn insert_events_returning_tx(
    conn: &mut PgConnection,
    session_id: Uuid,
    events: &[NewExamSessionEvent],
) -> Result<Vec<ExamSessionEvent>, AppError> {
    if events.is_empty() {
        return Ok(Vec::new());
    }
    let client_ids: Vec<&str> = events.iter().map(|e| e.client_id.as_str()).collect();
    let types: Vec<&str> = events.iter().map(|e| e.event_type.as_str()).collect();
    let violations: Vec<bool> = events.iter().map(|e| e.is_violation).collect();
    let details: Vec<Option<&str>> = events.iter().map(|e| e.detail.as_deref()).collect();
    let occurred: Vec<jiff_sqlx::Timestamp> = events
        .iter()
        .map(|e| jiff_sqlx::Timestamp::from(e.occurred_at))
        .collect();
    let rows: Vec<EventRow> = sqlx::query_as(
        "INSERT INTO exam_session_events
         (session_id, client_id, type, is_violation, detail, occurred_at)
         SELECT $1, u.client_id, u.event_type, u.is_violation, u.detail, u.occurred_at
         FROM UNNEST($2::text[], $3::text[], $4::bool[], $5::text[], $6::timestamptz[])
              AS u(client_id, event_type, is_violation, detail, occurred_at)
         ON CONFLICT (session_id, client_id) DO NOTHING
         RETURNING id, session_id, client_id, type, is_violation, detail, occurred_at, created_at",
    )
    .bind(session_id)
    .bind(&client_ids)
    .bind(&types)
    .bind(&violations)
    .bind(&details)
    .bind(&occurred)
    .fetch_all(conn)
    .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}

async fn fetch_requested_events_tx(
    conn: &mut PgConnection,
    session_id: Uuid,
    events: &[NewExamSessionEvent],
) -> Result<Vec<ExamSessionEvent>, AppError> {
    if events.is_empty() {
        return Ok(Vec::new());
    }
    let client_ids: Vec<&str> = events.iter().map(|e| e.client_id.as_str()).collect();
    let rows: Vec<EventRow> = sqlx::query_as(
        "SELECT id, session_id, client_id, type, is_violation, detail, occurred_at, created_at
         FROM exam_session_events
         WHERE session_id = $1 AND client_id = ANY($2)
         ORDER BY occurred_at ASC, id ASC",
    )
    .bind(session_id)
    .bind(&client_ids)
    .fetch_all(conn)
    .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}

fn build_events_patch(
    cur: &ExamSession,
    inserted: &[ExamSessionEvent],
    recovered_at: Option<Timestamp>,
    now: Timestamp,
) -> SessionPatch {
    let effective: Vec<&ExamSessionEvent> = inserted
        .iter()
        .filter(|e| recovered_at.is_none_or(|rec| e.occurred_at > rec))
        .collect();
    let added = i32::try_from(effective.iter().filter(|e| e.is_violation).count()).unwrap_or(0);
    let violation_count = cur.violation_count.saturating_add(added);
    let locked =
        cur.locked_by_violation || violation_count >= violation_limit_of(cur.policy.as_ref());
    let left_app = effective
        .iter()
        .find(|e| e.event_type == SessionEventType::LeftApp);
    SessionPatch {
        requires_token_reentry: Some(cur.requires_token_reentry || left_app.is_some()),
        locked_by_violation: Some(locked),
        violation_count: Some(violation_count),
        last_seen_at: PatchNullable::Set(now),
        absent_since: left_app.map_or(PatchNullable::Keep, |e| PatchNullable::Set(e.occurred_at)),
        ..SessionPatch::default()
    }
}

pub(crate) async fn record_session_events_tx(
    pool: &PgPool,
    session_id: Uuid,
    events: &[NewExamSessionEvent],
    now: Timestamp,
) -> Result<Option<(Vec<ExamSessionEvent>, ExamSession)>, AppError> {
    let mut tx = pool.begin().await?;
    let Some(cur) = lock_session_tx(&mut tx, session_id).await? else {
        return Ok(None);
    };
    if cur.status != ExamSessionStatus::InProgress {
        let stored = fetch_requested_events_tx(&mut tx, session_id, events).await?;
        tx.commit().await?;
        return Ok(Some((stored, cur)));
    }
    let inserted = insert_events_returning_tx(&mut tx, session_id, events).await?;
    let recovered_at: Option<jiff_sqlx::Timestamp> = sqlx::query_scalar(
        "SELECT MAX(created_at) FROM exam_session_audit_logs
         WHERE session_id = $1 AND action IN ('REOPEN_SESSION', 'RESET_SESSION')",
    )
    .bind(session_id)
    .fetch_one(&mut *tx)
    .await?;
    let patch = build_events_patch(
        &cur,
        &inserted,
        recovered_at.map(jiff_sqlx::Timestamp::to_jiff),
        now,
    );
    let updated = update_session_with_patch(&mut tx, &cur, &patch).await?;
    let stored = fetch_requested_events_tx(&mut tx, session_id, events).await?;
    tx.commit().await?;
    Ok(Some((stored, updated)))
}
