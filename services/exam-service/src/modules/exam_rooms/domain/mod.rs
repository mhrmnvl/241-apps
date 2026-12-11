pub mod attendance_scope;
pub mod audit;
pub mod errors;
pub mod monitor;
pub mod policies;
pub mod report_rules;
pub mod reports;

use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::ExamError;
pub use crate::modules::exam_activities::ExamEventStatus;
use crate::shared::policy::ExamType;

pub use audit::{ExamSessionAuditLog, NewExamSessionAuditLog, SessionAuditAction};
pub use errors::map_pg_conflict;
pub use policies::{
    MAX_EXTRA_MINUTES, MAX_PAST_END_MINUTES, MAX_REASON_LENGTH, MAX_TOTAL_EXTRA_MINUTES,
    MIN_EXTRA_MINUTES, MIN_RECOVERY_REASON_LENGTH, assert_extra_minutes, assert_recovery_reason,
    assert_total_extra_minutes, interleave_by_classroom, past_end_limit, room_scope,
};

pub const fn event_status_str(status: ExamEventStatus) -> &'static str {
    match status {
        ExamEventStatus::Draft => "DRAFT",
        ExamEventStatus::Active => "ACTIVE",
        ExamEventStatus::Completed => "COMPLETED",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamEvent {
    pub id: Uuid,
    pub semester_id: Uuid,
    pub name: String,
    pub exam_type: ExamType,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub late_tolerance_minutes: i32,
    pub min_submit_minutes: i32,
    pub status: ExamEventStatus,
    pub created_by_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct NewExamEvent {
    pub semester_id: Uuid,
    pub name: String,
    pub exam_type: ExamType,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub late_tolerance_minutes: i32,
    pub min_submit_minutes: i32,
    pub created_by_id: Uuid,
}

#[derive(Debug, Clone, Default)]
pub struct ExamEventEdit {
    pub name: Option<String>,
    pub exam_type: Option<ExamType>,
    pub starts_at: Option<DateTime<Utc>>,
    pub ends_at: Option<DateTime<Utc>>,
    pub late_tolerance_minutes: Option<i32>,
    pub min_submit_minutes: Option<i32>,
    pub status: Option<ExamEventStatus>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamRoom {
    pub id: Uuid,
    pub event_id: Uuid,
    pub code: String,
    pub name: String,
    pub building: Option<String>,
    pub capacity: i32,
    pub technician_user_id: Option<Uuid>,
    pub token_rotation: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct NewExamRoom {
    pub event_id: Uuid,
    pub code: String,
    pub name: String,
    pub building: Option<String>,
    pub capacity: i32,
    pub technician_user_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default)]
pub struct ExamRoomEdit {
    pub code: Option<String>,
    pub name: Option<String>,
    pub building: Option<Option<String>>,
    pub capacity: Option<i32>,
    pub technician_user_id: Option<Option<Uuid>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamRoomSeat {
    pub id: Uuid,
    pub room_id: Uuid,
    pub event_id: Uuid,
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub seat_number: i32,
    pub allow_late_entry: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewExamRoomSeat {
    pub student_id: Uuid,
    pub classroom_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssignSeatInput {
    pub room_id: Uuid,
    pub event_id: Uuid,
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub seat_number: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamRoomSupervisor {
    pub id: Uuid,
    pub room_id: Uuid,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub scheduled_user_id: Option<Uuid>,
    pub actual_user_id: Option<Uuid>,
    pub substituted_by_admin_id: Option<Uuid>,
    pub substitute_reason: Option<String>,
    pub substituted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExamSessionStatus {
    InProgress,
    Submitted,
    Expired,
    Graded,
}

impl FromStr for ExamSessionStatus {
    type Err = ExamError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "IN_PROGRESS" => Ok(Self::InProgress),
            "SUBMITTED" => Ok(Self::Submitted),
            "EXPIRED" => Ok(Self::Expired),
            "GRADED" => Ok(Self::Graded),
            _ => Err(ExamError::internal(format!("invalid session status: {s}"))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoverySession {
    pub id: Uuid,
    pub schedule_id: Uuid,
    pub user_id: Uuid,
    pub room_id: Option<Uuid>,
    pub seat_number: Option<i32>,
    pub status: ExamSessionStatus,
    pub violation_count: i32,
    pub locked_by_violation: bool,
    pub requires_token_reentry: bool,
    pub extra_minutes: i32,
    pub allow_late_entry: bool,
    pub deadline: DateTime<Utc>,
    pub finalize_at: DateTime<Utc>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub graded_at: Option<DateTime<Utc>>,
}
