use std::collections::HashSet;

use async_trait::async_trait;
use platform_core::error::AppError;
use uuid::Uuid;

pub use service_clients::employee::{
    EmployeeClient as HttpEmployeeLookup, EmployeeNumbers, Official,
};

#[async_trait]
pub trait EmployeeLookupPort: Send + Sync {
    async fn find_employee_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn find_numbers(&self, user_id: Uuid) -> Result<EmployeeNumbers, AppError>;
    async fn list_known_employees(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, AppError>;
    async fn find_principal(&self) -> Result<Option<Official>, AppError>;
}

#[async_trait]
impl EmployeeLookupPort for HttpEmployeeLookup {
    async fn find_employee_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        self.employee_id_of_user(user_id).await
    }

    async fn find_numbers(&self, user_id: Uuid) -> Result<EmployeeNumbers, AppError> {
        self.employee_numbers(user_id).await
    }

    async fn list_known_employees(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, AppError> {
        let found = self.employees_by_ids(ids).await?;
        Ok(found.into_iter().map(|employee| employee.id).collect())
    }

    async fn find_principal(&self) -> Result<Option<Official>, AppError> {
        self.principal().await
    }
}
