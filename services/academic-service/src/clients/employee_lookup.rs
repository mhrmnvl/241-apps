use async_trait::async_trait;
use platform_core::error::AppError;
pub use service_clients::employee::{EmployeeClient as HttpEmployeeLookup, EmployeeRef};
use uuid::Uuid;

#[async_trait]
pub trait EmployeeLookupPort: Send + Sync {
    async fn find_employee_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn employee_exists(&self, id: Uuid) -> Result<bool, AppError>;
    async fn list_employees_by_ids(&self, ids: &[Uuid]) -> Result<Vec<EmployeeRef>, AppError>;
}

#[async_trait]
impl EmployeeLookupPort for HttpEmployeeLookup {
    async fn find_employee_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        self.employee_id_of_user(user_id).await
    }

    async fn employee_exists(&self, id: Uuid) -> Result<bool, AppError> {
        Self::employee_exists(self, id).await
    }

    async fn list_employees_by_ids(&self, ids: &[Uuid]) -> Result<Vec<EmployeeRef>, AppError> {
        self.employees_by_ids(ids).await
    }
}
