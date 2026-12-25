use async_trait::async_trait;
use platform_core::error::AppError;
use uuid::Uuid;

pub use service_clients::employee::EmployeeClient as HttpEmployeeLookup;

#[async_trait]
pub trait EmployeeLookupPort: Send + Sync {
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn list_roster_user_ids(&self) -> Result<Vec<Uuid>, AppError>;
}

#[async_trait]
impl EmployeeLookupPort for HttpEmployeeLookup {
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        self.employee_id_of_user(user_id).await
    }

    async fn list_roster_user_ids(&self) -> Result<Vec<Uuid>, AppError> {
        let employees = self.directory().await?;
        Ok(employees.into_iter().map(|row| row.user_id).collect())
    }
}
