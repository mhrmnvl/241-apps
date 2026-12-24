use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use service_clients::admission::AdmissionClient;
pub use service_clients::admission::{
    AdmissionPaymentBankAccountRef, AdmissionPaymentRef, AdmissionPaymentStatus,
    AdmissionPaymentsQuery,
};

use crate::platform::normalize_optional_url;

#[async_trait]
pub trait AdmissionPaymentsPort: Send + Sync {
    async fn list_payments(
        &self,
        query: &AdmissionPaymentsQuery,
    ) -> Result<Vec<AdmissionPaymentRef>, AppError>;
}

pub struct HttpAdmissionPayments {
    admission: Option<AdmissionClient>,
}

impl HttpAdmissionPayments {
    pub fn new(client: ServiceClient, base_url: Option<String>) -> Self {
        Self {
            admission: normalize_optional_url(base_url)
                .map(|url| AdmissionClient::new(client, url)),
        }
    }
}

#[async_trait]
impl AdmissionPaymentsPort for HttpAdmissionPayments {
    async fn list_payments(
        &self,
        query: &AdmissionPaymentsQuery,
    ) -> Result<Vec<AdmissionPaymentRef>, AppError> {
        let Some(admission) = self.admission.as_ref() else {
            return Err(AppError::service_unavailable(
                "ADMISSION_SERVICE_NOT_CONFIGURED",
            ));
        };
        admission.payments(query).await
    }
}
