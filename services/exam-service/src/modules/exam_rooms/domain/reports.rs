use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_schedules::MakeupReason;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RoomReportStatus {
    Draft,
    Submitted,
    Verified,
}

impl RoomReportStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Submitted => "SUBMITTED",
            Self::Verified => "VERIFIED",
        }
    }
}

impl FromStr for RoomReportStatus {
    type Err = ExamError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "DRAFT" => Ok(Self::Draft),
            "SUBMITTED" => Ok(Self::Submitted),
            "VERIFIED" => Ok(Self::Verified),
            _ => Err(ExamError::internal(format!("invalid report status: {s}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RoomExecutionCondition {
    Smooth,
    TechnicalIssue,
    DisciplinaryNote,
}

impl RoomExecutionCondition {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Smooth => "SMOOTH",
            Self::TechnicalIssue => "TECHNICAL_ISSUE",
            Self::DisciplinaryNote => "DISCIPLINARY_NOTE",
        }
    }
}

impl FromStr for RoomExecutionCondition {
    type Err = ExamError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "SMOOTH" => Ok(Self::Smooth),
            "TECHNICAL_ISSUE" => Ok(Self::TechnicalIssue),
            "DISCIPLINARY_NOTE" => Ok(Self::DisciplinaryNote),
            _ => Err(ExamError::bad_request("Kondisi pelaksanaan tidak valid")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamRoomReportAttachment {
    pub storage_key: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub original_name: String,
    pub uploaded_by_id: Uuid,
    pub uploaded_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamRoomReport {
    pub id: Uuid,
    pub room_id: Uuid,
    pub supervisor_slot_id: Uuid,
    pub condition: RoomExecutionCondition,
    pub incident_notes: Option<String>,
    pub submitted_by_user_id: Option<Uuid>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub verified_by_user_id: Option<Uuid>,
    pub verified_at: Option<DateTime<Utc>>,
    pub status: RoomReportStatus,
    pub attachment: Option<ExamRoomReportAttachment>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default)]
pub struct ExamRoomReportDraft {
    pub condition: Option<RoomExecutionCondition>,
    pub incident_notes: Option<Option<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamRoomReportAbsence {
    pub id: Uuid,
    pub report_id: Uuid,
    pub student_id: Uuid,
    pub schedule_id: Uuid,
    pub reason: MakeupReason,
    pub note: Option<String>,
    pub recorded_by: Uuid,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct NewExamRoomReportAbsence {
    pub report_id: Uuid,
    pub student_id: Uuid,
    pub schedule_id: Uuid,
    pub reason: MakeupReason,
    pub note: Option<String>,
    pub recorded_by: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamRoomFieldNote {
    pub id: Uuid,
    pub report_id: Uuid,
    pub student_id: Uuid,
    pub session_id: Option<Uuid>,
    pub category: String,
    pub note: String,
    pub recorded_by: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamRoomFieldNoteWithSlot {
    pub note: ExamRoomFieldNote,
    pub room_id: Uuid,
    pub supervisor_slot_id: Uuid,
}

#[derive(Debug, Clone)]
pub struct NewExamRoomFieldNote {
    pub report_id: Uuid,
    pub student_id: Uuid,
    pub session_id: Option<Uuid>,
    pub category: String,
    pub note: String,
    pub recorded_by: Uuid,
}
