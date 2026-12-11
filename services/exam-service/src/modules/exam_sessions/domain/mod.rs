pub mod absence_gap;
pub mod access_attempt;
pub mod answer_shape;
pub mod client_gate;
pub mod enums;
pub mod my_exam_status;
pub mod paper;
pub mod session_times;

use chrono::{DateTime, Utc};
use serde_json::Value;
use uuid::Uuid;

use crate::modules::questions::AnswerPayload;
use crate::shared::policy::ExamPolicy;
pub use enums::{
    CallSuspensionReason, ExamClient, ExamSessionAuditLog, ExamSessionStatus, MyExamStatus,
    SessionAuditAction, SessionEventType, TimelineKind, session_status_str,
};

#[derive(Debug, Clone)]
pub struct ExamSession {
    pub id: Uuid,
    pub schedule_id: Uuid,
    pub student_id: Uuid,
    pub user_id: Uuid,
    pub device_id: Option<String>,
    pub enrollment_id: Option<Uuid>,
    pub shuffle_seed: String,
    pub started_at: DateTime<Utc>,
    pub deadline: DateTime<Utc>,
    pub finalize_at: DateTime<Utc>,
    pub status: ExamSessionStatus,
    pub submitted_at: Option<DateTime<Utc>>,
    pub raw_score: Option<f64>,
    pub max_score: Option<f64>,
    pub released_at: Option<DateTime<Utc>>,
    pub released_by_id: Option<Uuid>,
    pub graded_at: Option<DateTime<Utc>>,
    pub violation_count: i32,
    pub last_seen_at: Option<DateTime<Utc>>,
    pub absent_since: Option<DateTime<Utc>>,
    pub room_id: Option<Uuid>,
    pub seat_number: Option<i32>,
    pub requires_token_reentry: bool,
    pub locked_by_violation: bool,
    pub client: ExamClient,
    pub allow_late_entry: bool,
    pub extra_minutes: i32,
    pub kiosk_mode: String,
    pub synced_answer_count: i32,
    pub unsynced_count: i32,
    pub last_battery_level: Option<i32>,
    pub is_charging: Option<bool>,
    pub policy: Option<ExamPolicy>,
    pub dnd_granted: Option<bool>,
    pub lock_task_active: Option<bool>,
    pub battery_unrestricted: Option<bool>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct ExamAnswerRecord {
    pub id: Uuid,
    pub session_id: Uuid,
    pub question_id: Uuid,
    pub answer: AnswerPayload,
    pub client_id: String,
    pub received_after_deadline: bool,
    pub score: Option<f64>,
    pub graded_by_id: Option<Uuid>,
    pub graded_at: Option<DateTime<Utc>>,
    pub grade_note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct ExamSessionEvent {
    pub id: Uuid,
    pub session_id: Uuid,
    pub client_id: String,
    pub event_type: SessionEventType,
    pub is_violation: bool,
    pub detail: Option<String>,
    pub occurred_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct NewExamSessionEvent {
    pub client_id: String,
    pub event_type: SessionEventType,
    pub is_violation: bool,
    pub detail: Option<String>,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct SessionTimelineEntry {
    pub id: Uuid,
    pub kind: TimelineKind,
    pub occurred_at: DateTime<Utc>,
    pub event_type: Option<SessionEventType>,
    pub action: Option<SessionAuditAction>,
    pub is_violation: bool,
    pub detail: Option<String>,
    pub actor_id: Option<Uuid>,
    pub reason: Option<String>,
    pub metadata: Value,
}
