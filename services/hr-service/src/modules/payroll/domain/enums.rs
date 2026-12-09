use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::platform::presence_lookup::MonthlyPresenceSummary;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SalaryComponentType {
    Base,
    Allowance,
    AttendanceDriven,
    Deduction,
}

impl SalaryComponentType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Base => "BASE",
            Self::Allowance => "ALLOWANCE",
            Self::AttendanceDriven => "ATTENDANCE_DRIVEN",
            Self::Deduction => "DEDUCTION",
        }
    }

    pub fn parse_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "BASE" => Ok(Self::Base),
            "ALLOWANCE" => Ok(Self::Allowance),
            "ATTENDANCE_DRIVEN" => Ok(Self::AttendanceDriven),
            "DEDUCTION" => Ok(Self::Deduction),
            other => Err(AppError::internal(format!(
                "invalid salary component type in database: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AttendanceDriver {
    PresentDays,
    AbsentDays,
    LateCount,
    LateMinutes,
    EarlyLeaveCount,
    LeaveDays,
    OfficialDutyDays,
}

impl AttendanceDriver {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PresentDays => "PRESENT_DAYS",
            Self::AbsentDays => "ABSENT_DAYS",
            Self::LateCount => "LATE_COUNT",
            Self::LateMinutes => "LATE_MINUTES",
            Self::EarlyLeaveCount => "EARLY_LEAVE_COUNT",
            Self::LeaveDays => "LEAVE_DAYS",
            Self::OfficialDutyDays => "OFFICIAL_DUTY_DAYS",
        }
    }

    pub fn parse_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "PRESENT_DAYS" => Ok(Self::PresentDays),
            "ABSENT_DAYS" => Ok(Self::AbsentDays),
            "LATE_COUNT" => Ok(Self::LateCount),
            "LATE_MINUTES" => Ok(Self::LateMinutes),
            "EARLY_LEAVE_COUNT" => Ok(Self::EarlyLeaveCount),
            "LEAVE_DAYS" => Ok(Self::LeaveDays),
            "OFFICIAL_DUTY_DAYS" => Ok(Self::OfficialDutyDays),
            other => Err(AppError::internal(format!(
                "invalid attendance driver in database: {other}"
            ))),
        }
    }

    pub const fn count_from(self, summary: &MonthlyPresenceSummary) -> i32 {
        match self {
            Self::PresentDays => summary.present_days,
            Self::AbsentDays => summary.absent_days,
            Self::LateCount => summary.late_count,
            Self::LateMinutes => summary.late_minutes,
            Self::EarlyLeaveCount => summary.early_leave_count,
            Self::LeaveDays => summary.leave_days,
            Self::OfficialDutyDays => summary.official_duty_days,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PayrollRunStatus {
    Draft,
    Submitted,
    Approved,
}

impl PayrollRunStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Submitted => "SUBMITTED",
            Self::Approved => "APPROVED",
        }
    }

    pub fn parse_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "DRAFT" => Ok(Self::Draft),
            "SUBMITTED" => Ok(Self::Submitted),
            "APPROVED" => Ok(Self::Approved),
            other => Err(AppError::internal(format!(
                "invalid payroll run status in database: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PayrollRunKind {
    Original,
    Adjustment,
}

impl PayrollRunKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Original => "ORIGINAL",
            Self::Adjustment => "ADJUSTMENT",
        }
    }

    pub fn parse_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "ORIGINAL" => Ok(Self::Original),
            "ADJUSTMENT" => Ok(Self::Adjustment),
            other => Err(AppError::internal(format!(
                "invalid payroll run kind in database: {other}"
            ))),
        }
    }
}
