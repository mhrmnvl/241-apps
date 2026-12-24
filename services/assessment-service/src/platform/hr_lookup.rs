use std::collections::HashSet;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::http_helpers::post_ids_chunked;

const EMPLOYEE_BATCH_LIMIT: usize = 500;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeNumbers {
    pub nip: Option<String>,
    pub nuptk: Option<String>,
}

#[async_trait]
pub trait HrLookupPort: Send + Sync {
    async fn find_employee_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn find_numbers(&self, user_id: Uuid) -> Result<EmployeeNumbers, AppError>;
    async fn list_known_employees(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, AppError>;
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EmployeeByUserWire {
    employee_id: Option<Uuid>,
}

#[derive(Deserialize)]
struct EmployeeWire {
    id: Uuid,
}

pub struct HttpHrLookup {
    client: ServiceClient,
    base_url: String,
}

impl HttpHrLookup {
    pub fn new(client: ServiceClient, base_url: String) -> Self {
        Self { client, base_url }
    }
}

#[async_trait]
impl HrLookupPort for HttpHrLookup {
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

    async fn list_known_employees(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, AppError> {
        let path = "/employees/by-ids";
        let found: Vec<EmployeeWire> = post_ids_chunked(
            &self.client,
            &self.base_url,
            path,
            ids,
            EMPLOYEE_BATCH_LIMIT,
        )
        .await?;
        Ok(found.into_iter().map(|employee| employee.id).collect())
    }
}
