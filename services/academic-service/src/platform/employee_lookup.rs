use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::ids::dedup_uuids;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const BATCH_LIMIT: usize = 500;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeRef {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(default)]
    pub nip: Option<String>,
}

#[async_trait]
pub trait EmployeeLookupPort: Send + Sync {
    async fn find_employee_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn employee_exists(&self, id: Uuid) -> Result<bool, AppError>;
    async fn list_employees_by_ids(&self, ids: &[Uuid]) -> Result<Vec<EmployeeRef>, AppError>;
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
struct EmployeeByUserWire {
    employee_id: Option<Uuid>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EmployeeExistsWire {
    exists: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct IdsRequest<'a> {
    ids: &'a [Uuid],
}

#[async_trait]
impl EmployeeLookupPort for HttpEmployeeLookup {
    async fn find_employee_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        let path = format!("/employees/by-user/{user_id}");
        let wire: EmployeeByUserWire = self.client.get_data(&self.base_url, &path).await?;
        Ok(wire.employee_id)
    }

    async fn employee_exists(&self, id: Uuid) -> Result<bool, AppError> {
        let path = format!("/employees/{id}/exists");
        let wire: EmployeeExistsWire = self.client.get_data(&self.base_url, &path).await?;
        Ok(wire.exists)
    }

    async fn list_employees_by_ids(&self, ids: &[Uuid]) -> Result<Vec<EmployeeRef>, AppError> {
        let unique = dedup_uuids(ids.iter().copied());
        if unique.is_empty() {
            return Ok(Vec::new());
        }
        let mut results = Vec::with_capacity(unique.len());
        for chunk in unique.chunks(BATCH_LIMIT) {
            let batch: Vec<EmployeeRef> = self
                .client
                .post_data(
                    &self.base_url,
                    "/employees/by-ids",
                    &IdsRequest { ids: chunk },
                )
                .await?;
            results.extend(batch);
        }
        Ok(results)
    }
}
