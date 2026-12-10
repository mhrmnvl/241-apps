use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::credentials::PresenceSubjectType;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PresenceDayStatus {
    Present,
    Late,
    Absent,
    OnLeave,
    OfficialDuty,
    NotExpected,
}

impl PresenceDayStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Present => "PRESENT",
            Self::Late => "LATE",
            Self::Absent => "ABSENT",
            Self::OnLeave => "ON_LEAVE",
            Self::OfficialDuty => "OFFICIAL_DUTY",
            Self::NotExpected => "NOT_EXPECTED",
        }
    }

    pub fn parse_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "PRESENT" => Ok(Self::Present),
            "LATE" => Ok(Self::Late),
            "ABSENT" => Ok(Self::Absent),
            "ON_LEAVE" => Ok(Self::OnLeave),
            "OFFICIAL_DUTY" => Ok(Self::OfficialDuty),
            "NOT_EXPECTED" => Ok(Self::NotExpected),
            other => Err(AppError::internal(format!(
                "Invalid daily_presences.status in database: {other}"
            ))),
        }
    }

    pub const fn is_non_late(self) -> bool {
        !matches!(self, Self::Late)
    }

    pub const fn resets_early_leave(self) -> bool {
        matches!(
            self,
            Self::Absent | Self::OnLeave | Self::OfficialDuty | Self::NotExpected
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PresenceValueSource {
    Scan,
    Manual,
}

impl PresenceValueSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Scan => "SCAN",
            Self::Manual => "MANUAL",
        }
    }

    pub fn parse_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "SCAN" => Ok(Self::Scan),
            "MANUAL" => Ok(Self::Manual),
            other => Err(AppError::internal(format!(
                "Invalid daily_presences value source in database: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum CorrectableField {
    CheckInAt,
    CheckOutAt,
    Status,
    Note,
}

impl CorrectableField {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CheckInAt => "checkInAt",
            Self::CheckOutAt => "checkOutAt",
            Self::Status => "status",
            Self::Note => "note",
        }
    }

    pub fn parse_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "checkInAt" => Ok(Self::CheckInAt),
            "checkOutAt" => Ok(Self::CheckOutAt),
            "status" => Ok(Self::Status),
            "note" => Ok(Self::Note),
            other => Err(AppError::internal(format!(
                "Invalid presence_corrections.field in database: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailyPresenceRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub subject_type: PresenceSubjectType,
    pub date: NaiveDate,
    pub check_in_at: Option<DateTime<Utc>>,
    pub check_out_at: Option<DateTime<Utc>>,
    pub check_in_source: Option<PresenceValueSource>,
    pub check_out_source: Option<PresenceValueSource>,
    pub status: PresenceDayStatus,
    pub status_source: PresenceValueSource,
    pub late_minutes: i32,
    pub early_leave_minutes: i32,
    pub work_pattern_id: Option<Uuid>,
    pub leave_request_id: Option<Uuid>,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchPlan {
    pub check_in_at: Option<DateTime<Utc>>,
    pub check_out_at: Option<DateTime<Utc>>,
    pub check_in_source: Option<PresenceValueSource>,
    pub check_out_source: Option<PresenceValueSource>,
    pub status: PresenceDayStatus,
    pub status_source: PresenceValueSource,
    pub late_minutes: i32,
    pub early_leave_minutes: i32,
    pub note: Option<String>,
    pub changes: Vec<super::correction::CorrectionChange>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresenceCorrectionRow {
    pub id: Uuid,
    pub daily_presence_id: Uuid,
    pub field: CorrectableField,
    pub previous_value: Option<String>,
    pub new_value: Option<String>,
    pub reason: String,
    pub actor_id: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DailyPresenceDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub subject_type: PresenceSubjectType,
    pub date: NaiveDate,
    pub check_in_at: Option<DateTime<Utc>>,
    pub check_out_at: Option<DateTime<Utc>>,
    pub check_in_source: Option<PresenceValueSource>,
    pub check_out_source: Option<PresenceValueSource>,
    pub status: PresenceDayStatus,
    pub status_source: PresenceValueSource,
    pub late_minutes: i32,
    pub early_leave_minutes: i32,
    pub work_pattern_id: Option<Uuid>,
    pub leave_request_id: Option<Uuid>,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<DailyPresenceRow> for DailyPresenceDto {
    fn from(row: DailyPresenceRow) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            subject_type: row.subject_type,
            date: row.date,
            check_in_at: row.check_in_at,
            check_out_at: row.check_out_at,
            check_in_source: row.check_in_source,
            check_out_source: row.check_out_source,
            status: row.status,
            status_source: row.status_source,
            late_minutes: row.late_minutes,
            early_leave_minutes: row.early_leave_minutes,
            work_pattern_id: row.work_pattern_id,
            leave_request_id: row.leave_request_id,
            note: row.note,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}
