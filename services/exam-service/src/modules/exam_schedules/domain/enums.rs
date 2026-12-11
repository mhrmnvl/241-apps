use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::error::ExamError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExamScheduleStatus {
    Scheduled,
    Cancelled,
}

impl ExamScheduleStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Scheduled => "SCHEDULED",
            Self::Cancelled => "CANCELLED",
        }
    }
}

impl fmt::Display for ExamScheduleStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ExamScheduleStatus {
    type Err = ExamError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "SCHEDULED" => Ok(Self::Scheduled),
            "CANCELLED" => Ok(Self::Cancelled),
            _ => Err(ExamError::internal(format!("invalid schedule status: {s}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExamScheduleKind {
    Regular,
    Makeup,
}

impl ExamScheduleKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Regular => "REGULAR",
            Self::Makeup => "MAKEUP",
        }
    }
}

impl FromStr for ExamScheduleKind {
    type Err = ExamError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "REGULAR" => Ok(Self::Regular),
            "MAKEUP" => Ok(Self::Makeup),
            _ => Err(ExamError::internal(format!("invalid schedule kind: {s}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MakeupReason {
    Sick,
    Permitted,
    Absent,
    Other,
}

impl MakeupReason {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sick => "SICK",
            Self::Permitted => "PERMITTED",
            Self::Absent => "ABSENT",
            Self::Other => "OTHER",
        }
    }
}

impl FromStr for MakeupReason {
    type Err = ExamError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "SICK" => Ok(Self::Sick),
            "PERMITTED" => Ok(Self::Permitted),
            "ABSENT" => Ok(Self::Absent),
            "OTHER" => Ok(Self::Other),
            _ => Err(ExamError::internal(format!("invalid makeup reason: {s}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MakeupRefusal {
    AlreadySat,
    InProgress,
    OnLiveMakeup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ParticipantStatus {
    Waiting,
    SatRegular,
    InProgress,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SittingStatus {
    InProgress,
    Submitted,
    Expired,
    Graded,
}

impl FromStr for SittingStatus {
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
