use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeNumbers {
    pub nip: Option<String>,
    pub nuptk: Option<String>,
}

#[async_trait]
pub trait EmployeeLookupPort: Send + Sync {
    async fn find_employee_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn find_numbers(&self, user_id: Uuid) -> Result<EmployeeNumbers, AppError>;
    async fn employee_exists(&self, id: Uuid) -> Result<bool, AppError>;
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EmployeeByUserWire {
    employee_id: Option<Uuid>,
}

#[derive(Deserialize)]
struct EmployeeExistsWire {
    exists: bool,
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
    async fn find_employee_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        let resp: EmployeeByUserWire = self
            .client
            .get_data(&self.base_url, &format!("/employees/by-user/{user_id}"))
            .await?;
        Ok(resp.employee_id)
    }

    async fn find_numbers(&self, user_id: Uuid) -> Result<EmployeeNumbers, AppError> {
        self.client
            .get_data(
                &self.base_url,
                &format!("/employees/by-user/{user_id}/numbers"),
            )
            .await
    }

    async fn employee_exists(&self, id: Uuid) -> Result<bool, AppError> {
        let resp: EmployeeExistsWire = self
            .client
            .get_data(&self.base_url, &format!("/employees/{id}/exists"))
            .await?;
        Ok(resp.exists)
    }
}
