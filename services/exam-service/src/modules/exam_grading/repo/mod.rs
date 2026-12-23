pub(crate) mod grade_tx;
pub(crate) mod publications;
pub(crate) mod sessions;

use std::str::FromStr;

use platform_core::error::AppError;
use serde_json::Value;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::exam_sessions::{ExamAnswerRecord, ExamClient, ExamSession, ExamSessionStatus};
use crate::modules::questions::AnswerPayload;
use crate::shared::policy::{ExamType, default_policy, try_parse_policy};

pub(crate) const SESSION_COLS: &str =
    "id, schedule_id, student_id, user_id, device_id, enrollment_id,
    shuffle_seed, started_at, deadline, finalize_at, status, submitted_at, raw_score, max_score,
    released_at, released_by_id, graded_at, violation_count, last_seen_at, absent_since, room_id,
    seat_number, requires_token_reentry, locked_by_violation, client, allow_late_entry,
    extra_minutes, kiosk_mode, synced_answer_count, unsynced_count, last_battery_level,
    is_charging, policy, dnd_granted, lock_task_active, battery_unrestricted, created_at,
    updated_at";

pub(crate) const ANSWER_COLS: &str = "id, session_id, question_id, answer, client_id,
    received_after_deadline, score, graded_by_id, graded_at, grade_note, created_at, updated_at";

#[derive(FromRow)]
pub(crate) struct SessionRow {
    id: Uuid,
    schedule_id: Uuid,
    student_id: Uuid,
    user_id: Uuid,
    device_id: Option<String>,
    enrollment_id: Option<Uuid>,
    shuffle_seed: String,
    started_at: jiff_sqlx::Timestamp,
    deadline: jiff_sqlx::Timestamp,
    finalize_at: jiff_sqlx::Timestamp,
    status: String,
    submitted_at: Option<jiff_sqlx::Timestamp>,
    raw_score: Option<f64>,
    max_score: Option<f64>,
    released_at: Option<jiff_sqlx::Timestamp>,
    released_by_id: Option<Uuid>,
    graded_at: Option<jiff_sqlx::Timestamp>,
    violation_count: i32,
    last_seen_at: Option<jiff_sqlx::Timestamp>,
    absent_since: Option<jiff_sqlx::Timestamp>,
    room_id: Option<Uuid>,
    seat_number: Option<i32>,
    requires_token_reentry: bool,
    locked_by_violation: bool,
    client: String,
    allow_late_entry: bool,
    extra_minutes: i32,
    kiosk_mode: String,
    synced_answer_count: i32,
    unsynced_count: i32,
    last_battery_level: Option<i32>,
    is_charging: Option<bool>,
    policy: Option<Value>,
    dnd_granted: Option<bool>,
    lock_task_active: Option<bool>,
    battery_unrestricted: Option<bool>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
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
pub(crate) struct AnswerRow {
    id: Uuid,
    session_id: Uuid,
    question_id: Uuid,
    answer: Value,
    client_id: String,
    received_after_deadline: bool,
    score: Option<f64>,
    graded_by_id: Option<Uuid>,
    graded_at: Option<jiff_sqlx::Timestamp>,
    grade_note: Option<String>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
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
