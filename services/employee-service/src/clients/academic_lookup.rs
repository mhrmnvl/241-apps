use async_trait::async_trait;
use platform_core::error::AppError;
pub use service_clients::academic::AcademicClient as HttpAcademicLookup;
use uuid::Uuid;

#[async_trait]
pub trait AcademicLookupPort: Send + Sync {
    async fn list_employee_ids_for_academic_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<Uuid>, AppError>;
}

#[async_trait]
impl AcademicLookupPort for HttpAcademicLookup {
    async fn list_employee_ids_for_academic_year(
        &self,
        academic_year_id: Uuid,
    ) -> Result<Vec<Uuid>, AppError> {
        self.teaching_employee_ids(academic_year_id).await
    }
}
