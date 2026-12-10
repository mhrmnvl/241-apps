use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use uuid::Uuid;

#[async_trait]
pub trait AcademicLookupPort: Send + Sync {
    async fn list_employee_ids_for_academic_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<Uuid>, AppError>;
}

pub struct HttpAcademicLookup {
    client: ServiceClient,
    base_url: String,
}

impl HttpAcademicLookup {
    pub fn new(client: ServiceClient, base_url: impl Into<String>) -> Self {
        Self {
            client,
            base_url: base_url.into(),
        }
    }
}

#[async_trait]
impl AcademicLookupPort for HttpAcademicLookup {
    async fn list_employee_ids_for_academic_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<Uuid>, AppError> {
        let path = format!("/teaching-assignments/employee-ids?academicYearId={academic_year_id}");
        self.client.get_data(&self.base_url, &path).await
    }
}
