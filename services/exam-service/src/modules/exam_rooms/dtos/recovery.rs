use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_rooms::domain::{
    ExamRoomSupervisor, ExamSessionAuditLog, ExamSessionStatus, RecoverySession, SessionAuditAction,
};
use crate::modules::exam_schedules::ExamLifecycle;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecoveryReasonRequest {
    #[schema(min_length = 5, max_length = 300)]
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExtendRoomTimeRequest {
    #[schema(minimum = 1, maximum = 120)]
    pub minutes: i32,
    #[schema(min_length = 5, max_length = 300)]
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RecoverySessionDto {
    pub session_id: Uuid,
    pub schedule_id: Uuid,
    pub room_id: Option<Uuid>,
    pub status: ExamSessionStatus,
    pub violation_count: i32,
    pub locked_by_violation: bool,
    pub requires_token_reentry: bool,
    pub extra_minutes: i32,
    pub allow_late_entry: bool,
    pub deadline: Timestamp,
    pub finalize_at: Timestamp,
    pub submitted_at: Option<Timestamp>,
    pub graded_at: Option<Timestamp>,
}

impl From<RecoverySession> for RecoverySessionDto {
    fn from(s: RecoverySession) -> Self {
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

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SeatFlagDto {
    pub student_id: Uuid,
    pub allow_late_entry: bool,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssignSupervisorRequest {
    #[serde(default)]
    pub scheduled_user_id: Option<Uuid>,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    #[schema(min_length = 5, max_length = 300)]
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SubstituteSupervisorRequest {
    pub actual_user_id: Uuid,
    #[schema(min_length = 5, max_length = 200)]
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AuditLogDto {
    pub id: Uuid,
    pub session_id: Option<Uuid>,
    pub room_id: Option<Uuid>,
    pub action: SessionAuditAction,
    pub actor_id: Uuid,
    pub reason: String,
    pub metadata: Value,
    pub created_at: Timestamp,
}

impl From<ExamSessionAuditLog> for AuditLogDto {
    fn from(row: ExamSessionAuditLog) -> Self {
        Self {
            id: row.id,
            session_id: row.session_id,
            room_id: row.room_id,
            action: row.action,
            actor_id: row.actor_id,
            reason: row.reason,
            metadata: row.metadata,
            created_at: row.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SupervisorSlotDto {
    pub slot_id: Uuid,
    pub room_id: Uuid,
    pub scheduled_user_id: Option<Uuid>,
    pub actual_user_id: Option<Uuid>,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub lifecycle: ExamLifecycle,
}

impl From<ExamRoomSupervisor> for SupervisorSlotDto {
    fn from(slot: ExamRoomSupervisor) -> Self {
        Self {
            slot_id: slot.id,
            room_id: slot.room_id,
            scheduled_user_id: slot.scheduled_user_id,
            actual_user_id: slot.actual_user_id,
            starts_at: slot.starts_at,
            ends_at: slot.ends_at,
            lifecycle: ExamLifecycle::at(Timestamp::now(), slot.starts_at, slot.ends_at),
        }
    }
}
