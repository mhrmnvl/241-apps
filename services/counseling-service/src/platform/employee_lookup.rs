use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeDirectoryRef {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(default)]
    pub nip: Option<String>,
    #[serde(default)]
    pub positions: Vec<String>,
}

#[async_trait]
pub trait EmployeeLookupPort: Send + Sync {
    async fn list_directory(&self) -> Result<Vec<EmployeeDirectoryRef>, AppError>;
}

pub struct HttpEmployeeLookup {
    client: ServiceClient,
    base_url: String,
}

impl HttpEmployeeLookup {
    pub fn new(client: ServiceClient, base_url: String) -> Self {
        Self { client, base_url }
    }
}

#[async_trait]
impl EmployeeLookupPort for HttpEmployeeLookup {
    async fn list_directory(&self) -> Result<Vec<EmployeeDirectoryRef>, AppError> {
        self.client
            .get_data(&self.base_url, "/employees/directory")
            .await
    }
}
