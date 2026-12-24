use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use platform_core::service_client::{Page, ServiceClient};
use service_clients::admission::AdmissionClient;
pub use service_clients::admission::{
    AdmissionApplicationRef, AdmissionSearchQuery, AdmissionStatusFilter,
};
use uuid::Uuid;

use crate::platform::normalize_optional_url;

#[async_trait]
pub trait AdmissionLookupPort: Send + Sync {
    async fn list_applications(
        &self,
        query: &AdmissionSearchQuery,
        page: NormalizedPagination,
    ) -> Result<Page<AdmissionApplicationRef>, AppError>;
    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<Vec<AdmissionApplicationRef>, AppError>;
}

pub struct HttpAdmissionLookup {
    admission: Option<AdmissionClient>,
}

impl HttpAdmissionLookup {
    pub fn new(client: ServiceClient, base_url: Option<String>) -> Self {
        Self {
            admission: normalize_optional_url(base_url)
                .map(|url| AdmissionClient::new(client, url)),
        }
    }

    fn admission(&self) -> Result<&AdmissionClient, AppError> {
        self.admission
            .as_ref()
            .ok_or_else(|| AppError::service_unavailable("ADMISSION_SERVICE_NOT_CONFIGURED"))
    }
}

#[async_trait]
impl AdmissionLookupPort for HttpAdmissionLookup {
    async fn list_applications(
        &self,
        query: &AdmissionSearchQuery,
        page: NormalizedPagination,
    ) -> Result<Page<AdmissionApplicationRef>, AppError> {
        self.admission()?
            .applications_page(query, page.page, page.limit)
            .await
    }

    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<Vec<AdmissionApplicationRef>, AppError> {
        if user_ids.is_empty() {
            return Ok(Vec::new());
        }
        self.admission()?.applications_by_user_ids(user_ids).await
    }
}
