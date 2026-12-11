use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::ExamError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SessionAuditAction {
    ReleaseDevice,
    ReopenSession,
    ResetSession,
    ExtendTime,
    AllowWebClient,
    AllowLateEntry,
    RotateRoomToken,
    SubstituteSupervisor,
    AssignSupervisor,
    SubmitRoomReport,
    VerifyRoomReport,
    ReopenRoomReport,
    ClosedByAdmin,
    ResetCredentials,
    ReplaceRoomReportFile,
    UploadAttendanceFile,
}

impl SessionAuditAction {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ReleaseDevice => "RELEASE_DEVICE",
            Self::ReopenSession => "REOPEN_SESSION",
            Self::ResetSession => "RESET_SESSION",
            Self::ExtendTime => "EXTEND_TIME",
            Self::AllowWebClient => "ALLOW_WEB_CLIENT",
            Self::AllowLateEntry => "ALLOW_LATE_ENTRY",
            Self::RotateRoomToken => "ROTATE_ROOM_TOKEN",
            Self::SubstituteSupervisor => "SUBSTITUTE_SUPERVISOR",
            Self::AssignSupervisor => "ASSIGN_SUPERVISOR",
            Self::SubmitRoomReport => "SUBMIT_ROOM_REPORT",
            Self::VerifyRoomReport => "VERIFY_ROOM_REPORT",
            Self::ReopenRoomReport => "REOPEN_ROOM_REPORT",
            Self::ClosedByAdmin => "CLOSED_BY_ADMIN",
            Self::ResetCredentials => "RESET_CREDENTIALS",
            Self::ReplaceRoomReportFile => "REPLACE_ROOM_REPORT_FILE",
            Self::UploadAttendanceFile => "UPLOAD_ATTENDANCE_FILE",
        }
    }
}

impl FromStr for SessionAuditAction {
    type Err = ExamError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "RELEASE_DEVICE" => Ok(Self::ReleaseDevice),
            "REOPEN_SESSION" => Ok(Self::ReopenSession),
            "RESET_SESSION" => Ok(Self::ResetSession),
            "EXTEND_TIME" => Ok(Self::ExtendTime),
            "ALLOW_WEB_CLIENT" => Ok(Self::AllowWebClient),
            "ALLOW_LATE_ENTRY" => Ok(Self::AllowLateEntry),
            "ROTATE_ROOM_TOKEN" => Ok(Self::RotateRoomToken),
            "SUBSTITUTE_SUPERVISOR" => Ok(Self::SubstituteSupervisor),
            "ASSIGN_SUPERVISOR" => Ok(Self::AssignSupervisor),
            "SUBMIT_ROOM_REPORT" => Ok(Self::SubmitRoomReport),
            "VERIFY_ROOM_REPORT" => Ok(Self::VerifyRoomReport),
            "REOPEN_ROOM_REPORT" => Ok(Self::ReopenRoomReport),
            "CLOSED_BY_ADMIN" => Ok(Self::ClosedByAdmin),
            "RESET_CREDENTIALS" => Ok(Self::ResetCredentials),
            "REPLACE_ROOM_REPORT_FILE" => Ok(Self::ReplaceRoomReportFile),
            "UPLOAD_ATTENDANCE_FILE" => Ok(Self::UploadAttendanceFile),
            _ => Err(ExamError::internal(format!("invalid audit action: {s}"))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamSessionAuditLog {
    pub id: Uuid,
    pub session_id: Option<Uuid>,
    pub room_id: Option<Uuid>,
    pub schedule_id: Option<Uuid>,
    pub action: SessionAuditAction,
    pub actor_id: Uuid,
    pub reason: String,
    pub metadata: Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct NewExamSessionAuditLog {
    pub session_id: Option<Uuid>,
    pub room_id: Option<Uuid>,
    pub schedule_id: Option<Uuid>,
    pub action: SessionAuditAction,
    pub actor_id: Uuid,
    pub reason: String,
    pub metadata: Value,
}
