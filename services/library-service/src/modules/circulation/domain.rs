use chrono::{DateTime, Duration, NaiveDate, Utc};
use chrono_tz::Tz;
use platform_core::error::AppError;
use platform_core::time::jakarta_date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::policy::domain::BorrowerType;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LoanStatus {
    Active,
    Returned,
    Lost,
}

impl LoanStatus {
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Active => "ACTIVE",
            Self::Returned => "RETURNED",
            Self::Lost => "LOST",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "ACTIVE" => Ok(Self::Active),
            "RETURNED" => Ok(Self::Returned),
            "LOST" => Ok(Self::Lost),
            _ => Err(AppError::internal(format!("invalid loan status: {raw}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReturnCondition {
    Good,
    Damaged,
}

impl ReturnCondition {
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Good => "GOOD",
            Self::Damaged => "DAMAGED",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "GOOD" => Ok(Self::Good),
            "DAMAGED" => Ok(Self::Damaged),
            _ => Err(AppError::internal(format!(
                "invalid return condition: {raw}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FineReason {
    Overdue,
    LostBook,
    DamagedBook,
}

impl FineReason {
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Overdue => "OVERDUE",
            Self::LostBook => "LOST_BOOK",
            Self::DamagedBook => "DAMAGED_BOOK",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "OVERDUE" => Ok(Self::Overdue),
            "LOST_BOOK" => Ok(Self::LostBook),
            "DAMAGED_BOOK" => Ok(Self::DamagedBook),
            _ => Err(AppError::internal(format!("invalid fine reason: {raw}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FineStatus {
    Unpaid,
    Paid,
    Waived,
}

impl FineStatus {
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Unpaid => "UNPAID",
            Self::Paid => "PAID",
            Self::Waived => "WAIVED",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "UNPAID" => Ok(Self::Unpaid),
            "PAID" => Ok(Self::Paid),
            "WAIVED" => Ok(Self::Waived),
            _ => Err(AppError::internal(format!("invalid fine status: {raw}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LoanSortBy {
    #[default]
    BorrowedAt,
    DueDate,
    Status,
}

impl LoanSortBy {
    pub fn as_sql_column(self) -> &'static str {
        match self {
            Self::BorrowedAt => "l.borrowed_at",
            Self::DueDate => "l.due_date",
            Self::Status => "l.status",
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BookLoan {
    pub id: Uuid,
    pub copy_id: Uuid,
    pub copy_code: String,
    pub title_id: Uuid,
    pub title: String,
    pub author: String,
    pub borrower_user_id: Uuid,
    pub borrower_type: BorrowerType,
    pub status: LoanStatus,
    pub is_overdue: bool,
    pub borrowed_at: DateTime<Utc>,
    pub due_date: NaiveDate,
    pub returned_at: Option<DateTime<Utc>>,
    pub return_condition: Option<ReturnCondition>,
    pub renewal_count: i16,
    pub issued_by_user_id: Uuid,
    pub returned_by_user_id: Option<Uuid>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LoanFine {
    pub id: Uuid,
    pub loan_id: Uuid,
    pub borrower_user_id: Uuid,
    pub reason: FineReason,
    pub overdue_days: i32,
    pub amount_rupiah: i64,
    pub status: FineStatus,
    pub paid_at: Option<DateTime<Utc>>,
    pub waived_at: Option<DateTime<Utc>>,
    pub waive_reason: Option<String>,
    pub handled_by_user_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LoanSettlement {
    pub loan: BookLoan,
    pub fines: Vec<LoanFine>,
}

pub fn compute_due_date(borrowed_at: DateTime<Utc>, duration_days: i16, tz: Tz) -> NaiveDate {
    let start = jakarta_date(borrowed_at, tz);
    start + Duration::days(i64::from(duration_days))
}

pub fn compute_overdue_days(due_date: NaiveDate, at: DateTime<Utc>, tz: Tz) -> i32 {
    let local_day = jakarta_date(at, tz);
    let diff = (local_day - due_date).num_days();
    if diff <= 0 {
        0
    } else {
        i32::try_from(diff).unwrap_or(i32::MAX)
    }
}

pub fn compute_overdue_fine(overdue_days: i32, daily_fine_rupiah: i64) -> i64 {
    if overdue_days <= 0 || daily_fine_rupiah <= 0 {
        return 0;
    }
    i64::from(overdue_days).saturating_mul(daily_fine_rupiah)
}
