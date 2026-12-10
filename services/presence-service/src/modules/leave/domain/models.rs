use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::credentials::PresenceSubjectType;
use crate::modules::daily_records::PresenceDayStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LeaveTreatment {
    OnLeave,
    OfficialDuty,
}

impl LeaveTreatment {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OnLeave => "ON_LEAVE",
            Self::OfficialDuty => "OFFICIAL_DUTY",
        }
    }

    pub fn parse_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "ON_LEAVE" => Ok(Self::OnLeave),
            "OFFICIAL_DUTY" => Ok(Self::OfficialDuty),
            other => Err(AppError::internal(format!(
                "Invalid leave_types.treatment in database: {other}"
            ))),
        }
    }
}

impl From<LeaveTreatment> for PresenceDayStatus {
    fn from(value: LeaveTreatment) -> Self {
        match value {
            LeaveTreatment::OnLeave => Self::OnLeave,
            LeaveTreatment::OfficialDuty => Self::OfficialDuty,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LeaveRequestStatus {
    Pending,
    Approved,
    Rejected,
    Withdrawn,
}

impl LeaveRequestStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Approved => "APPROVED",
            Self::Rejected => "REJECTED",
            Self::Withdrawn => "WITHDRAWN",
        }
    }

    pub fn parse_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "PENDING" => Ok(Self::Pending),
            "APPROVED" => Ok(Self::Approved),
            "REJECTED" => Ok(Self::Rejected),
            "WITHDRAWN" => Ok(Self::Withdrawn),
            other => Err(AppError::internal(format!(
                "Invalid leave_requests.status in database: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaveTypeRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub treatment: LeaveTreatment,
    pub consumes_quota: bool,
    pub annual_quota: Option<i32>,
    pub requires_document: bool,
    pub applies_to: PresenceSubjectType,
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaveTypeSummary {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub treatment: LeaveTreatment,
}

impl From<&LeaveTypeRow> for LeaveTypeSummary {
    fn from(row: &LeaveTypeRow) -> Self {
        Self {
            id: row.id,
            code: row.code.clone(),
            name: row.name.clone(),
            treatment: row.treatment,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaveRequestRow {
    pub id: Uuid,
    pub requester_id: Uuid,
    pub leave_type_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub reason: String,
    pub document_file_id: Option<Uuid>,
    pub status: LeaveRequestStatus,
    pub approver_id: Option<Uuid>,
    pub decided_at: Option<DateTime<Utc>>,
    pub decision_reason: Option<String>,
    pub working_day_count: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaveRequestWithType {
    pub request: LeaveRequestRow,
    pub leave_type: LeaveTypeSummary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaveBalanceRow {
    pub leave_type_id: Uuid,
    pub code: String,
    pub name: String,
    pub year: i32,
    pub quota: i32,
    pub used: i32,
    pub remaining: i32,
}

#[derive(Debug, Clone, Default)]
pub struct ListLeaveRequestsFilter {
    pub requester_id: Option<Uuid>,
    pub status: Option<LeaveRequestStatus>,
    pub year: Option<i32>,
}
