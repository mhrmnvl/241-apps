use async_trait::async_trait;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use service_clients::hr::EmployeeDirectoryRow;
pub use service_clients::hr::HrClient as HttpHrLookup;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HrDirectoryRef {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(default)]
    pub nip: Option<String>,
    #[serde(default)]
    pub positions: Vec<String>,
}

impl From<EmployeeDirectoryRow> for HrDirectoryRef {
    fn from(employee: EmployeeDirectoryRow) -> Self {
        Self {
            id: employee.id,
            user_id: employee.user_id,
            nip: employee.nip,
            positions: employee.positions,
        }
    }
}

#[async_trait]
pub trait HrLookupPort: Send + Sync {
    async fn list_directory(&self) -> Result<Vec<HrDirectoryRef>, AppError>;
}

#[async_trait]
impl HrLookupPort for HttpHrLookup {
    async fn list_directory(&self) -> Result<Vec<HrDirectoryRef>, AppError> {
        let rows = self.directory().await?;
        Ok(rows.into_iter().map(HrDirectoryRef::from).collect())
    }
}
