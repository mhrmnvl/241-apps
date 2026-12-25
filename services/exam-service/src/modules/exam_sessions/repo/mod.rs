pub(super) mod access_attempts;
pub(super) mod answers;
pub(super) mod answers_batch;
pub(super) mod events;
pub(super) mod finalize;
pub(super) mod heartbeat_tx;
pub(super) mod recovery;
pub(super) mod session_patch;
pub(super) mod session_queries;
pub(super) mod session_tx;
pub(super) mod sessions;
pub(super) mod suspension_tx;
pub(super) mod telemetry_tx;

use std::str::FromStr;

use platform_core::error::AppError;
use serde_json::Value;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::modules::exam_sessions::domain::{
    ExamAnswerRecord, ExamClient, ExamSession, ExamSessionStatus,
};
use crate::modules::questions::AnswerPayload;
use crate::shared::policy::{ExamType, default_policy, try_parse_policy};

pub(super) const SESSION_COLS: &str =
    "id, schedule_id, student_id, user_id, device_id, enrollment_id,
    shuffle_seed, started_at, deadline, finalize_at, status, submitted_at, raw_score, max_score,
    released_at, released_by_id, graded_at, violation_count, last_seen_at, absent_since, room_id,
    seat_number, requires_token_reentry, locked_by_violation, client, allow_late_entry,
    extra_minutes, kiosk_mode, synced_answer_count, unsynced_count, last_battery_level,
    is_charging, policy, dnd_granted, lock_task_active, battery_unrestricted, created_at,
    updated_at";

pub(super) const ANSWER_COLS: &str = "id, session_id, question_id, answer, client_id,
    received_after_deadline, score, graded_by_id, graded_at, grade_note, created_at, updated_at";

#[derive(FromRow)]
pub struct SessionRow {
    pub id: Uuid,
    pub schedule_id: Uuid,
    pub student_id: Uuid,
    pub user_id: Uuid,
    pub device_id: Option<String>,
    pub enrollment_id: Option<Uuid>,
    pub shuffle_seed: String,
    pub started_at: jiff_sqlx::Timestamp,
    pub deadline: jiff_sqlx::Timestamp,
    pub finalize_at: jiff_sqlx::Timestamp,
    pub status: String,
    pub submitted_at: Option<jiff_sqlx::Timestamp>,
    pub raw_score: Option<f64>,
    pub max_score: Option<f64>,
    pub released_at: Option<jiff_sqlx::Timestamp>,
    pub released_by_id: Option<Uuid>,
    pub graded_at: Option<jiff_sqlx::Timestamp>,
    pub violation_count: i32,
    pub last_seen_at: Option<jiff_sqlx::Timestamp>,
    pub absent_since: Option<jiff_sqlx::Timestamp>,
    pub room_id: Option<Uuid>,
    pub seat_number: Option<i32>,
    pub requires_token_reentry: bool,
    pub locked_by_violation: bool,
    pub client: String,
    pub allow_late_entry: bool,
    pub extra_minutes: i32,
    pub kiosk_mode: String,
    pub synced_answer_count: i32,
    pub unsynced_count: i32,
    pub last_battery_level: Option<i32>,
    pub is_charging: Option<bool>,
    pub policy: Option<Value>,
    pub dnd_granted: Option<bool>,
    pub lock_task_active: Option<bool>,
    pub battery_unrestricted: Option<bool>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<SessionRow> for ExamSession {
    type Error = AppError;

    fn try_from(r: SessionRow) -> Result<Self, Self::Error> {
        let base = default_policy(ExamType::Midterm);
        let policy = r.policy.as_ref().and_then(|v| try_parse_policy(v, base));
        Ok(Self {
            id: r.id,
            schedule_id: r.schedule_id,
            student_id: r.student_id,
            user_id: r.user_id,
            device_id: r.device_id,
            enrollment_id: r.enrollment_id,
            shuffle_seed: r.shuffle_seed,
            started_at: r.started_at.to_jiff(),
            deadline: r.deadline.to_jiff(),
            finalize_at: r.finalize_at.to_jiff(),
            status: ExamSessionStatus::from_str(&r.status)?,
            submitted_at: r.submitted_at.map(jiff_sqlx::Timestamp::to_jiff),
            raw_score: r.raw_score,
            max_score: r.max_score,
            released_at: r.released_at.map(jiff_sqlx::Timestamp::to_jiff),
            released_by_id: r.released_by_id,
            graded_at: r.graded_at.map(jiff_sqlx::Timestamp::to_jiff),
            violation_count: r.violation_count,
            last_seen_at: r.last_seen_at.map(jiff_sqlx::Timestamp::to_jiff),
            absent_since: r.absent_since.map(jiff_sqlx::Timestamp::to_jiff),
            room_id: r.room_id,
            seat_number: r.seat_number,
            requires_token_reentry: r.requires_token_reentry,
            locked_by_violation: r.locked_by_violation,
            client: ExamClient::from_str(&r.client)?,
            allow_late_entry: r.allow_late_entry,
            extra_minutes: r.extra_minutes,
            kiosk_mode: r.kiosk_mode,
            synced_answer_count: r.synced_answer_count,
            unsynced_count: r.unsynced_count,
            last_battery_level: r.last_battery_level,
            is_charging: r.is_charging,
            policy,
            dnd_granted: r.dnd_granted,
            lock_task_active: r.lock_task_active,
            battery_unrestricted: r.battery_unrestricted,
            created_at: r.created_at.to_jiff(),
            updated_at: r.updated_at.to_jiff(),
        })
    }
}

#[derive(FromRow)]
pub struct AnswerRow {
    pub id: Uuid,
    pub session_id: Uuid,
    pub question_id: Uuid,
    pub answer: Value,
    pub client_id: String,
    pub received_after_deadline: bool,
    pub score: Option<f64>,
    pub graded_by_id: Option<Uuid>,
    pub graded_at: Option<jiff_sqlx::Timestamp>,
    pub grade_note: Option<String>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<AnswerRow> for ExamAnswerRecord {
    type Error = AppError;

    fn try_from(r: AnswerRow) -> Result<Self, Self::Error> {
        let answer: AnswerPayload = serde_json::from_value(r.answer)
            .map_err(|err| AppError::internal(format!("corrupt exam answer payload: {err}")))?;
        Ok(Self {
            id: r.id,
            session_id: r.session_id,
            question_id: r.question_id,
            answer,
            client_id: r.client_id,
            received_after_deadline: r.received_after_deadline,
            score: r.score,
            graded_by_id: r.graded_by_id,
            graded_at: r.graded_at.map(jiff_sqlx::Timestamp::to_jiff),
            grade_note: r.grade_note,
            created_at: r.created_at.to_jiff(),
            updated_at: r.updated_at.to_jiff(),
        })
    }
}

pub(super) fn is_pg_unique_violation(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505"))
}

pub(super) struct SessionAuditInsert<'a> {
    pub session_id: Uuid,
    pub room_id: Option<Uuid>,
    pub schedule_id: Uuid,
    pub action: &'a str,
    pub actor_id: Uuid,
    pub reason: &'a str,
    pub metadata: &'a Value,
}

pub(super) async fn insert_session_audit_tx(
    conn: &mut PgConnection,
    entry: &SessionAuditInsert<'_>,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO exam_session_audit_logs
         (session_id, room_id, schedule_id, action, actor_id, reason, metadata)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(entry.session_id)
    .bind(entry.room_id)
    .bind(entry.schedule_id)
    .bind(entry.action)
    .bind(entry.actor_id)
    .bind(entry.reason)
    .bind(entry.metadata)
    .execute(conn)
    .await?;
    Ok(())
}
