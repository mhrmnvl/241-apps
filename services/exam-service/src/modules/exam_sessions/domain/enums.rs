use std::str::FromStr;

use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

pub use crate::modules::exam_rooms::{ExamSessionAuditLog, ExamSessionStatus, SessionAuditAction};

pub const fn session_status_str(status: ExamSessionStatus) -> &'static str {
    match status {
        ExamSessionStatus::InProgress => "IN_PROGRESS",
        ExamSessionStatus::Submitted => "SUBMITTED",
        ExamSessionStatus::Expired => "EXPIRED",
        ExamSessionStatus::Graded => "GRADED",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExamClient {
    Istiqra,
    Seb,
}

impl ExamClient {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Istiqra => "ISTIQRA",
            Self::Seb => "SEB",
        }
    }
}

impl FromStr for ExamClient {
    type Err = AppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "ISTIQRA" => Ok(Self::Istiqra),
            "SEB" => Ok(Self::Seb),
            _ => Err(AppError::internal(format!("invalid exam client: {s}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MyExamStatus {
    Upcoming,
    Open,
    InProgress,
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SessionEventType {
    PermissionDialog,
    ScreenOff,
    FocusLostBrief,
    OverlayOrShade,
    CallOrMicActive,
    AbsenceGap,
    ScreenShareDetected,
    LeftApp,
    ViolationLocked,
    CallSuspended,
}

impl SessionEventType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PermissionDialog => "PERMISSION_DIALOG",
            Self::ScreenOff => "SCREEN_OFF",
            Self::FocusLostBrief => "FOCUS_LOST_BRIEF",
            Self::OverlayOrShade => "OVERLAY_OR_SHADE",
            Self::CallOrMicActive => "CALL_OR_MIC_ACTIVE",
            Self::AbsenceGap => "ABSENCE_GAP",
            Self::ScreenShareDetected => "SCREEN_SHARE_DETECTED",
            Self::LeftApp => "LEFT_APP",
            Self::ViolationLocked => "VIOLATION_LOCKED",
            Self::CallSuspended => "CALL_SUSPENDED",
        }
    }
}

impl FromStr for SessionEventType {
    type Err = AppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "PERMISSION_DIALOG" => Ok(Self::PermissionDialog),
            "SCREEN_OFF" => Ok(Self::ScreenOff),
            "FOCUS_LOST_BRIEF" => Ok(Self::FocusLostBrief),
            "OVERLAY_OR_SHADE" => Ok(Self::OverlayOrShade),
            "CALL_OR_MIC_ACTIVE" => Ok(Self::CallOrMicActive),
            "ABSENCE_GAP" => Ok(Self::AbsenceGap),
            "SCREEN_SHARE_DETECTED" => Ok(Self::ScreenShareDetected),
            "LEFT_APP" => Ok(Self::LeftApp),
            "VIOLATION_LOCKED" => Ok(Self::ViolationLocked),
            "CALL_SUSPENDED" => Ok(Self::CallSuspended),
            _ => Err(AppError::internal(format!("invalid event type: {s}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CallSuspensionReason {
    Call,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TimelineKind {
    Event,
    Audit,
}
