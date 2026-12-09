use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BorrowerType {
    Student,
    Employee,
}

impl BorrowerType {
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Student => "STUDENT",
            Self::Employee => "EMPLOYEE",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "STUDENT" => Ok(Self::Student),
            "EMPLOYEE" => Ok(Self::Employee),
            _ => Err(AppError::internal(format!("invalid borrower_type: {raw}"))),
        }
    }

    pub fn from_path(raw: &str) -> Result<Self, AppError> {
        match raw.to_ascii_uppercase().as_str() {
            "STUDENT" => Ok(Self::Student),
            "EMPLOYEE" => Ok(Self::Employee),
            _ => Err(AppError::bad_request(
                "Jenis peminjam harus STUDENT atau EMPLOYEE",
            )),
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LibraryPolicy {
    pub borrower_type: BorrowerType,
    pub max_active_loans: i16,
    pub loan_duration_days: i16,
    pub max_renewals: i16,
    pub renewal_duration_days: i16,
    pub daily_fine_rupiah: i64,
    pub block_borrow_on_overdue: bool,
    pub block_borrow_on_unpaid_fine: bool,
    pub updated_at: DateTime<Utc>,
    pub updated_by_user_id: Option<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePolicyInput {
    pub max_active_loans: i16,
    pub loan_duration_days: i16,
    pub max_renewals: i16,
    pub renewal_duration_days: i16,
    pub daily_fine_rupiah: i64,
    pub block_borrow_on_overdue: bool,
    pub block_borrow_on_unpaid_fine: bool,
}

impl UpdatePolicyInput {
    pub fn validate(&self) -> Result<(), AppError> {
        if self.max_active_loans < 1 {
            return Err(AppError::bad_request("Maksimal pinjaman aktif minimal 1"));
        }
        if self.loan_duration_days < 1 {
            return Err(AppError::bad_request("Durasi pinjaman minimal 1 hari"));
        }
        if self.max_renewals < 0 {
            return Err(AppError::bad_request(
                "Batas perpanjangan tidak boleh negatif",
            ));
        }
        if self.renewal_duration_days < 1 {
            return Err(AppError::bad_request("Durasi perpanjangan minimal 1 hari"));
        }
        if self.daily_fine_rupiah < 0 {
            return Err(AppError::bad_request(
                "Tarif denda harian tidak boleh negatif",
            ));
        }
        Ok(())
    }
}
