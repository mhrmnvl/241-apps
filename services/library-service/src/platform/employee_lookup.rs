use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::Deserialize;
use uuid::Uuid;

#[async_trait]
pub trait EmployeeLookupPort: Send + Sync {
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn list_roster_user_ids(&self) -> Result<Vec<Uuid>, AppError>;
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ByUserWire {
    employee_id: Option<Uuid>,
}

#[async_trait]
impl EmployeeLookupPort for HttpEmployeeLookup {
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        let path = format!("/employees/by-user/{user_id}");
        let wire: ByUserWire = self.client.get_data(&self.base_url, &path).await?;
        Ok(wire.employee_id)
    }

    async fn list_roster_user_ids(&self) -> Result<Vec<Uuid>, AppError> {
        self.client
            .get_data(&self.base_url, "/employees/roster")
            .await
    }
}
