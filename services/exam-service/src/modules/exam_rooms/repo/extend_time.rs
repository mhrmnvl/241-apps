use std::collections::HashMap;
use std::str::FromStr;

use jiff::{SignedDuration, Timestamp};
use serde_json::json;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::{
    ExamSessionStatus, MAX_PAST_END_MINUTES, NewExamSessionAuditLog, RecoverySession,
    SessionAuditAction, assert_total_extra_minutes, past_end_limit,
};

use super::acquire_xact_lock;
use super::audit::insert_audit_tx;

#[derive(sqlx::FromRow)]
struct SessionRow {
    id: Uuid,
    schedule_id: Uuid,
    user_id: Uuid,
    room_id: Option<Uuid>,
    seat_number: Option<i32>,
    status: String,
    violation_count: i32,
    locked_by_violation: bool,
    requires_token_reentry: bool,
    extra_minutes: i32,
    allow_late_entry: bool,
    deadline: jiff_sqlx::Timestamp,
    finalize_at: jiff_sqlx::Timestamp,
    submitted_at: Option<jiff_sqlx::Timestamp>,
    graded_at: Option<jiff_sqlx::Timestamp>,
}

impl TryFrom<SessionRow> for RecoverySession {
    type Error = ExamError;

    fn try_from(r: SessionRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: r.id,
            schedule_id: r.schedule_id,
            user_id: r.user_id,
            room_id: r.room_id,
            seat_number: r.seat_number,
            status: ExamSessionStatus::from_str(&r.status)?,
            violation_count: r.violation_count,
            locked_by_violation: r.locked_by_violation,
            requires_token_reentry: r.requires_token_reentry,
            extra_minutes: r.extra_minutes,
            allow_late_entry: r.allow_late_entry,
            deadline: r.deadline.to_jiff(),
            finalize_at: r.finalize_at.to_jiff(),
            submitted_at: r.submitted_at.map(jiff_sqlx::Timestamp::to_jiff),
            graded_at: r.graded_at.map(jiff_sqlx::Timestamp::to_jiff),
        })
    }
}

fn validate_running_extensions(
    sessions: &[RecoverySession],
    schedule_ends: &HashMap<Uuid, Timestamp>,
    added_minutes: i32,
) -> Result<(), ExamError> {
    let delta = SignedDuration::from_mins(i64::from(added_minutes));
    for session in sessions {
        assert_total_extra_minutes(session.extra_minutes + added_minutes)?;
        let Some(&ends_at) = schedule_ends.get(&session.schedule_id) else {
            return Err(ExamError::conflict(
                "SCHEDULE_NOT_FOUND",
                "Jadwal ujian tidak ditemukan",
            ));
        };
        let limit = past_end_limit(ends_at);
        if session.deadline + delta > limit {
            let left = limit
                .duration_since(session.deadline)
                .as_millis()
                .div_euclid(60_000)
                .max(0);
            let seat_label = session
                .seat_number
                .map_or_else(|| "-".to_owned(), |n| n.to_string());
            return Err(ExamError::conflict(
                "EXTEND_TIME_PAST_LIMIT",
                format!(
                    "Tambahan waktu melewati batas {MAX_PAST_END_MINUTES} menit setelah jam selesai ujian (kursi {seat_label}, sisa {left} menit)"
                ),
            ));
        }
    }
    Ok(())
}

async fn extend_one_session_tx(
    conn: &mut PgConnection,
    session: &RecoverySession,
    room_id: Uuid,
    added_minutes: i32,
    actor_id: Uuid,
    reason: &str,
) -> Result<RecoverySession, ExamError> {
    let delta = SignedDuration::from_mins(i64::from(added_minutes));
    let next_row: SessionRow = sqlx::query_as(
        "UPDATE exam_sessions
         SET extra_minutes = extra_minutes + $2, deadline = $3, finalize_at = $4, updated_at = NOW()
         WHERE id = $1
         RETURNING id, schedule_id, user_id, room_id, seat_number, status, violation_count,
                   locked_by_violation, requires_token_reentry, extra_minutes, allow_late_entry,
                   deadline, finalize_at, submitted_at, graded_at",
    )
    .bind(session.id)
    .bind(added_minutes)
    .bind(jiff_sqlx::Timestamp::from(session.deadline + delta))
    .bind(jiff_sqlx::Timestamp::from(session.finalize_at + delta))
    .fetch_one(&mut *conn)
    .await?;
    let next = RecoverySession::try_from(next_row)?;
    insert_audit_tx(
        conn,
        &NewExamSessionAuditLog {
            session_id: Some(next.id),
            room_id: next.room_id,
            schedule_id: Some(next.schedule_id),
            action: SessionAuditAction::ExtendTime,
            actor_id,
            reason: reason.to_owned(),
            metadata: json!({ "roomId": room_id, "minutes": added_minutes }),
        },
    )
    .await?;
    Ok(next)
}

pub(crate) async fn extend_room_time_atomic(
    pool: &PgPool,
    room_id: Uuid,
    added_minutes: i32,
    actor_id: Uuid,
    reason: &str,
) -> Result<Vec<RecoverySession>, ExamError> {
    let mut tx = pool.begin().await?;
    acquire_xact_lock(&mut tx, &format!("exam:room:extend:{room_id}")).await?;
    let rows: Vec<SessionRow> = sqlx::query_as(
        "SELECT id, schedule_id, user_id, room_id, seat_number, status, violation_count,
                locked_by_violation, requires_token_reentry, extra_minutes, allow_late_entry,
                deadline, finalize_at, submitted_at, graded_at
         FROM exam_sessions
         WHERE room_id = $1 AND status = 'IN_PROGRESS'
         ORDER BY seat_number ASC NULLS LAST, id ASC FOR UPDATE",
    )
    .bind(room_id)
    .fetch_all(&mut *tx)
    .await?;
    let running: Vec<RecoverySession> = rows
        .into_iter()
        .map(TryInto::try_into)
        .collect::<Result<Vec<_>, _>>()?;
    if running.is_empty() {
        tx.commit().await?;
        return Ok(Vec::new());
    }
    let sched_ids: Vec<Uuid> = running.iter().map(|s| s.schedule_id).collect();
    let ends_rows: Vec<(Uuid, jiff_sqlx::Timestamp)> =
        sqlx::query_as("SELECT id, ends_at FROM exam_schedules WHERE id = ANY($1)")
            .bind(&sched_ids)
            .fetch_all(&mut *tx)
            .await?;
    let schedule_ends: HashMap<Uuid, Timestamp> = ends_rows
        .into_iter()
        .map(|(id, ends_at)| (id, ends_at.to_jiff()))
        .collect();
    validate_running_extensions(&running, &schedule_ends, added_minutes)?;

    let mut updated = Vec::with_capacity(running.len());
    for session in &running {
        let next =
            extend_one_session_tx(&mut tx, session, room_id, added_minutes, actor_id, reason)
                .await?;
        updated.push(next);
    }
    tx.commit().await?;
    Ok(updated)
}
