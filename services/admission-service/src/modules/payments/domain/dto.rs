use std::fmt;
use std::str::FromStr;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::applicant::AdmissionPaymentDto;
use crate::modules::bank_accounts::BankAccountRefDto;
use crate::shared::enums::{AdmissionPaymentStatus, AdmissionStatus};
use crate::shared::http_utils::{deserialize_optional_from_str, deserialize_optional_uuid};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum PaymentQueueStatus {
    Pending,
    Verified,
    Rejected,
}

impl PaymentQueueStatus {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Verified => "VERIFIED",
            Self::Rejected => "REJECTED",
        }
    }
}

impl fmt::Display for PaymentQueueStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for PaymentQueueStatus {
    type Err = &'static str;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw {
            "PENDING" => Ok(Self::Pending),
            "VERIFIED" => Ok(Self::Verified),
            "REJECTED" => Ok(Self::Rejected),
            _ => Err("payment status must be PENDING, VERIFIED, or REJECTED"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerifyPaymentStatus {
    Verified,
    Rejected,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PaymentQueueQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    #[serde(default, deserialize_with = "deserialize_optional_from_str")]
    #[param(value_type = Option<PaymentQueueStatus>)]
    pub status: Option<PaymentQueueStatus>,
    pub search: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_uuid")]
    #[param(value_type = Option<Uuid>)]
    pub wave_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EligibleApplicationsQuery {
    pub search: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct VerifyPaymentRequest {
    pub status: VerifyPaymentStatus,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CancelPaymentRequest {
    pub note: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[expect(dead_code, reason = "multipart schema for OpenAPI generation")]
pub(crate) struct AddPaymentForm {
    pub application_id: Uuid,
    pub bank_name: String,
    pub bank_account_id: Uuid,
    pub sender_account_name: String,
    #[schema(format = Date)]
    pub transfer_date: String,
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct VerifyPaymentInput {
    pub application_id: Uuid,
    pub status: VerifyPaymentStatus,
    pub note: Option<String>,
    pub admin_id: Uuid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PaymentQueueCountsDto {
    pub pending: i64,
    pub verified: i64,
    pub rejected: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PaymentQueueMetaDto {
    pub page: i64,
    pub limit: i64,
    pub total: i64,
    pub counts: PaymentQueueCountsDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PaymentQueueProofFileDto {
    pub id: Uuid,
    pub original_name: String,
    pub mime_type: String,
    pub storage_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PaymentQueueRowDto {
    pub payment_id: Uuid,
    pub application_id: Uuid,
    pub registration_number: String,
    pub applicant_name: String,
    pub application_status: AdmissionStatus,
    pub wave_id: Uuid,
    pub wave_name: String,
    pub amount: i64,
    pub status: AdmissionPaymentStatus,
    pub note: Option<String>,
    pub bank_name: Option<String>,
    pub sender_account_name: Option<String>,
    pub transfer_date: Option<Timestamp>,
    pub bank_account: Option<BankAccountRefDto>,
    pub proof_file: Option<PaymentQueueProofFileDto>,
    pub proof_uploaded_by_staff: bool,
    pub verified_by_id: Option<Uuid>,
    pub verified_at: Option<Timestamp>,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EligibleApplicationDto {
    pub application_id: Uuid,
    pub registration_number: String,
    pub applicant_name: String,
    pub application_status: AdmissionStatus,
    pub wave_name: String,
    pub amount: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaymentDecisionDto {
    pub id: Uuid,
    pub application_id: Uuid,
    pub status: AdmissionPaymentStatus,
    pub note: Option<String>,
    pub verified_by_id: Option<Uuid>,
    pub verified_at: Option<Timestamp>,
}

impl From<AdmissionPaymentDto> for PaymentDecisionDto {
    fn from(p: AdmissionPaymentDto) -> Self {
        Self {
            id: p.id,
            application_id: p.application_id,
            status: p.status,
            note: p.note,
            verified_by_id: p.verified_by_id,
            verified_at: p.verified_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct InternalPaymentDto {
    pub payment_id: Uuid,
    pub application_id: Uuid,
    pub registration_number: String,
    pub applicant_name: String,
    pub wave_name: String,
    pub amount: i64,
    pub status: AdmissionPaymentStatus,
    pub transfer_date: Option<Timestamp>,
    pub verified_at: Option<Timestamp>,
    pub bank_account: Option<BankAccountRefDto>,
}
