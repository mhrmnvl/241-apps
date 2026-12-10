use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::platform::{build_path_with_query, normalize_optional_url};
use crate::shared::money::parse_exact_rupiah_json;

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
    pub transfer_date: Option<String>,
    #[serde(default)]
    pub verified_at: Option<String>,
    #[serde(default)]
    pub bank_account: Option<AdmissionPaymentBankAccountRef>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawAdmissionPaymentRow {
    payment_id: Uuid,
    application_id: Uuid,
    registration_number: String,
    applicant_name: String,
    wave_name: String,
    amount: Value,
    status: AdmissionPaymentStatus,
    #[serde(default)]
    transfer_date: Option<String>,
    #[serde(default)]
    verified_at: Option<String>,
    #[serde(default)]
    bank_account: Option<AdmissionPaymentBankAccountRef>,
}

#[async_trait]
pub trait AdmissionPaymentsPort: Send + Sync {
    async fn list_payments(
        &self,
        query: &AdmissionPaymentsQuery,
    ) -> Result<Vec<AdmissionPaymentRef>, AppError>;
}

pub struct HttpAdmissionPayments {
    client: ServiceClient,
    base_url: Option<String>,
}

impl HttpAdmissionPayments {
    pub fn new(client: ServiceClient, base_url: Option<String>) -> Self {
        Self {
            client,
            base_url: normalize_optional_url(base_url),
        }
    }

    fn require_base_url(&self) -> Result<&str, AppError> {
        self.base_url.as_deref().ok_or_else(|| {
            AppError::service_unavailable("Layanan PPDB belum dikonfigurasi pada server ini")
        })
    }
}

#[async_trait]
impl AdmissionPaymentsPort for HttpAdmissionPayments {
    async fn list_payments(
        &self,
        query: &AdmissionPaymentsQuery,
    ) -> Result<Vec<AdmissionPaymentRef>, AppError> {
        let base_url = self.require_base_url()?;
        let mut params = Vec::new();
        if !query.statuses.is_empty() {
            let joined = query
                .statuses
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(",");
            params.push(("statuses", joined));
        }
        if let Some(limit) = query.limit {
            params.push(("limit", limit.to_string()));
        }
        let path = build_path_with_query("/admissions/internal/payments", &params);
        let raw_rows: Vec<RawAdmissionPaymentRow> = self.client.get_data(base_url, &path).await?;
        raw_rows
            .into_iter()
            .map(|row| {
                let amount = parse_exact_rupiah_json(&row.amount).map_err(|_| {
                    tracing::error!(
                        payment_id = %row.payment_id,
                        "admission-service returned invalid monetary amount"
                    );
                    AppError::service_unavailable("Nominal pembayaran PPDB tidak valid")
                })?;
                Ok(AdmissionPaymentRef {
                    payment_id: row.payment_id,
                    application_id: row.application_id,
                    registration_number: row.registration_number,
                    applicant_name: row.applicant_name,
                    wave_name: row.wave_name,
                    amount,
                    status: row.status,
                    transfer_date: row.transfer_date,
                    verified_at: row.verified_at,
                    bank_account: row.bank_account,
                })
            })
            .collect()
    }
}
