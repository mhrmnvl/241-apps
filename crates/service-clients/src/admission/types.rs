use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdmissionStatusFilter {
    Draft,
    Submitted,
    RevisionNeeded,
    Verified,
    Accepted,
    Enrolling,
    Rejected,
    Enrolled,
}

impl AdmissionStatusFilter {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Submitted => "SUBMITTED",
            Self::RevisionNeeded => "REVISION_NEEDED",
            Self::Verified => "VERIFIED",
            Self::Accepted => "ACCEPTED",
            Self::Enrolling => "ENROLLING",
            Self::Rejected => "REJECTED",
            Self::Enrolled => "ENROLLED",
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct AdmissionSearchQuery {
    pub search: Option<String>,
    pub status: Option<AdmissionStatusFilter>,
    pub wave_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AdmissionApplicationRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub registration_number: String,
    pub full_name: String,
    pub status: AdmissionStatusFilter,
    pub wave_id: Uuid,
    #[serde(default)]
    pub wave_name: Option<String>,
    #[serde(default)]
    pub target_grade_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdmissionPaymentStatus {
    Unpaid,
    Pending,
    Verified,
    Rejected,
}

impl AdmissionPaymentStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unpaid => "UNPAID",
            Self::Pending => "PENDING",
            Self::Verified => "VERIFIED",
            Self::Rejected => "REJECTED",
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct AdmissionPaymentsQuery {
    pub statuses: Vec<AdmissionPaymentStatus>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AdmissionPaymentBankAccountRef {
    pub id: Uuid,
    pub bank_name: String,
    pub account_number: String,
    pub account_holder: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AdmissionPaymentRef {
    pub payment_id: Uuid,
    pub application_id: Uuid,
    pub registration_number: String,
    pub applicant_name: String,
    pub wave_name: String,
    pub amount: i64,
    pub status: AdmissionPaymentStatus,
    #[serde(default)]
    #[schema(format = DateTime)]
    pub transfer_date: Option<String>,
    #[serde(default)]
    pub verified_at: Option<String>,
    #[serde(default)]
    pub bank_account: Option<AdmissionPaymentBankAccountRef>,
}
