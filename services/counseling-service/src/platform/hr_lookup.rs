use async_trait::async_trait;
use platform_core::error::AppError;

pub use service_clients::hr::{EmployeeDirectoryRow, HrClient as HttpHrLookup};

#[async_trait]
pub trait HrLookupPort: Send + Sync {
    async fn list_directory(&self) -> Result<Vec<EmployeeDirectoryRow>, AppError>;
}

#[async_trait]
impl HrLookupPort for HttpHrLookup {
    async fn list_directory(&self) -> Result<Vec<EmployeeDirectoryRow>, AppError> {
        self.directory().await
    }
}
