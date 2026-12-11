use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::error::ExamError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ActivityTokenMode {
    Rotating,
    Static,
}

impl ActivityTokenMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Rotating => "ROTATING",
            Self::Static => "STATIC",
        }
    }
}

impl FromStr for ActivityTokenMode {
    type Err = ExamError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "ROTATING" => Ok(Self::Rotating),
            "STATIC" => Ok(Self::Static),
            _ => Err(ExamError::internal(format!("invalid token_mode: {s}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ActivityStatus {
    Draft,
    Scheduled,
    Active,
    Closed,
}

impl ActivityStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Scheduled => "SCHEDULED",
            Self::Active => "ACTIVE",
            Self::Closed => "CLOSED",
        }
    }
}

impl fmt::Display for ActivityStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ActivityStatus {
    type Err = ExamError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "DRAFT" => Ok(Self::Draft),
            "SCHEDULED" => Ok(Self::Scheduled),
            "ACTIVE" => Ok(Self::Active),
            "CLOSED" => Ok(Self::Closed),
            _ => Err(ExamError::internal(format!("invalid activity status: {s}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExamDeliveryMode {
    Online,
    Offline,
}

impl ExamDeliveryMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Online => "ONLINE",
            Self::Offline => "OFFLINE",
        }
    }
}

impl FromStr for ExamDeliveryMode {
    type Err = ExamError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "ONLINE" => Ok(Self::Online),
            "OFFLINE" => Ok(Self::Offline),
            _ => Err(ExamError::internal(format!("invalid delivery_mode: {s}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExamOfflineKind {
    Written,
    Practical,
}

impl ExamOfflineKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Written => "WRITTEN",
            Self::Practical => "PRACTICAL",
        }
    }
}

impl FromStr for ExamOfflineKind {
    type Err = ExamError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "WRITTEN" => Ok(Self::Written),
            "PRACTICAL" => Ok(Self::Practical),
            _ => Err(ExamError::internal(format!("invalid offline_kind: {s}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExamEventStatus {
    Draft,
    Active,
    Completed,
}

impl FromStr for ExamEventStatus {
    type Err = ExamError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "DRAFT" => Ok(Self::Draft),
            "ACTIVE" => Ok(Self::Active),
            "COMPLETED" => Ok(Self::Completed),
            _ => Err(ExamError::internal(format!("invalid event status: {s}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AutoStatusReason {
    AutoOpen,
    AutoClose,
}

impl AutoStatusReason {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AutoOpen => "AUTO_OPEN",
            Self::AutoClose => "AUTO_CLOSE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReadinessKey {
    Package,
    Schedules,
    Seats,
    Numbers,
    Supervisors,
    Technicians,
    LateTolerance,
}
