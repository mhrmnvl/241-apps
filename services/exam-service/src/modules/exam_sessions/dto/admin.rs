use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

pub use crate::modules::exam_rooms::{AuditLogDto, RecoveryReasonRequest, RecoverySessionDto};
use crate::modules::exam_sessions::domain::{
    ExamClient, ExamSession, ExamSessionStatus, SessionAuditAction, SessionEventType,
    SessionTimelineEntry, TimelineKind,
};

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ScheduleSessionsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleSessionDto {
    pub session_id: Uuid,
    pub student_id: Uuid,
    pub student_name: Option<String>,
    pub student_nis: Option<String>,
    pub participant_number: Option<String>,
    pub status: ExamSessionStatus,
    pub client: ExamClient,
    pub started_at: Timestamp,
    pub submitted_at: Option<Timestamp>,
    pub raw_score: Option<f64>,
    pub max_score: Option<f64>,
    pub device_bound: bool,
    pub violation_count: i32,
    pub can_release: bool,
}

impl ScheduleSessionDto {
    pub fn from_session(
        s: &ExamSession,
        student_name: Option<String>,
        student_nis: Option<String>,
        participant_number: Option<String>,
        can_release: bool,
    ) -> Self {
        Self {
            session_id: s.id,
            student_id: s.student_id,
            student_name,
            student_nis,
            participant_number,
            status: s.status,
            client: s.client,
            started_at: s.started_at,
            submitted_at: s.submitted_at,
            raw_score: s.raw_score,
            max_score: s.max_score,
            device_bound: s.device_id.is_some(),
            violation_count: s.violation_count,
            can_release,
        }
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExtendSessionTimeRequest {
    #[schema(minimum = 1, maximum = 120)]
    pub minutes: i32,
    #[schema(min_length = 5, max_length = 300)]
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SessionTimelineEntryDto {
    pub id: Uuid,
    pub kind: TimelineKind,
    pub occurred_at: Timestamp,
    #[serde(rename = "type")]
    pub event_type: Option<SessionEventType>,
    pub action: Option<SessionAuditAction>,
    pub is_violation: bool,
    pub detail: Option<String>,
    pub actor_id: Option<Uuid>,
    pub reason: Option<String>,
    pub metadata: Value,
}

impl From<SessionTimelineEntry> for SessionTimelineEntryDto {
    fn from(entry: SessionTimelineEntry) -> Self {
        Self {
            id: entry.id,
            kind: entry.kind,
            occurred_at: entry.occurred_at,
            event_type: entry.event_type,
            action: entry.action,
            is_violation: entry.is_violation,
            detail: entry.detail,
            actor_id: entry.actor_id,
            reason: entry.reason,
            metadata: entry.metadata,
        }
    }
}

impl From<ExamSession> for RecoverySessionDto {
    fn from(s: ExamSession) -> Self {
        Self {
            session_id: s.id,
            schedule_id: s.schedule_id,
            room_id: s.room_id,
            status: s.status,
            violation_count: s.violation_count,
            locked_by_violation: s.locked_by_violation,
            requires_token_reentry: s.requires_token_reentry,
            extra_minutes: s.extra_minutes,
            allow_late_entry: s.allow_late_entry,
            deadline: s.deadline,
            finalize_at: s.finalize_at,
            submitted_at: s.submitted_at,
            graded_at: s.graded_at,
        }
    }
}
