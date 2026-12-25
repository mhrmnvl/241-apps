use async_trait::async_trait;
use platform_core::error::AppError;

pub use service_clients::employee::{EmployeeDirectoryRow, EmployeeClient as HttpEmployeeLookup};

#[async_trait]
pub trait EmployeeLookupPort: Send + Sync {
    async fn list_directory(&self) -> Result<Vec<EmployeeDirectoryRow>, AppError>;
}

#[async_trait]
impl EmployeeLookupPort for HttpEmployeeLookup {
    async fn list_directory(&self) -> Result<Vec<EmployeeDirectoryRow>, AppError> {
        self.directory().await
    }
}
