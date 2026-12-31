mod payroll;

use serde::{Deserialize, Serialize};
use service_kit::cache::TtlCache;
use service_kit::error::AppError;
use service_kit::service_client::ServiceClient;
use uuid::Uuid;

pub use payroll::*;

use crate::REFERENCE_TTL;
use crate::provider::{Provider, with_query};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeRef {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(default)]
    pub nip: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmployeeNumbers {
    #[serde(default)]
    pub nip: Option<String>,
    #[serde(default)]
    pub nuptk: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeDirectoryRow {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(default)]
    pub nip: Option<String>,
    #[serde(default)]
    pub positions: Vec<String>,
    #[serde(default)]
    pub category_codes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeadershipMember {
    pub user_id: Uuid,
    pub position_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeePublicSummary {
    pub total_employees: i64,
    pub teacher_count: i64,
    pub staff_count: i64,
    pub leadership: Vec<LeadershipMember>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Official {
    pub code: String,
    pub employee_id: Uuid,
    pub name: String,
    pub title: String,
    #[serde(default)]
    pub nip: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EmployeeByUser {
    employee_id: Option<Uuid>,
}

#[derive(Deserialize)]
struct Exists {
    exists: bool,
}

pub struct EmployeeClient {
    provider: Provider,
    directory: TtlCache<(), Vec<EmployeeDirectoryRow>>,
}

impl EmployeeClient {
    pub fn new(client: ServiceClient, base_url: impl Into<String>) -> Self {
        Self {
            provider: Provider::new(client, base_url),
            directory: TtlCache::new(REFERENCE_TTL, 1),
        }
    }

    pub async fn employee_id_of_user(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        let found: EmployeeByUser = self
            .provider
            .get(&format!("/employees/by-user/{user_id}"))
            .await?;
        Ok(found.employee_id)
    }

    pub async fn employee_numbers(&self, user_id: Uuid) -> Result<EmployeeNumbers, AppError> {
        self.provider
            .get(&format!("/employees/by-user/{user_id}/numbers"))
            .await
    }

    pub async fn employee_exists(&self, id: Uuid) -> Result<bool, AppError> {
        let answer: Exists = self
            .provider
            .get(&format!("/employees/{id}/exists"))
            .await?;
        Ok(answer.exists)
    }

    pub async fn employees_by_ids(&self, ids: &[Uuid]) -> Result<Vec<EmployeeRef>, AppError> {
        self.provider.by_ids("/employees/by-ids", ids).await
    }

    pub async fn directory(&self) -> Result<Vec<EmployeeDirectoryRow>, AppError> {
        self.provider.get("/employees/directory").await
    }

    pub async fn directory_cached(&self) -> Result<Vec<EmployeeDirectoryRow>, AppError> {
        self.directory.get_or_fetch((), self.directory()).await
    }

    pub async fn principal(&self) -> Result<Option<Official>, AppError> {
        let holders: Vec<Official> = self
            .provider
            .get("/employees/officials?codes=PRINCIPAL")
            .await?;
        Ok(holders.into_iter().next())
    }

    pub async fn public_summary(&self) -> Result<EmployeePublicSummary, AppError> {
        self.provider.get("/employees/public-summary").await
    }

    pub async fn payroll_runs(
        &self,
        query: &PayrollRunsQuery,
    ) -> Result<Vec<PayrollRunRef>, AppError> {
        let path = with_query(
            "/payroll/internal/runs",
            &[
                ("year", query.year.map(|year| year.to_string())),
                (
                    "status",
                    query.status.map(|status| status.as_str().to_owned()),
                ),
            ],
        );
        let runs: Vec<PayrollRunRef> = self.provider.get_nested(&path).await?;
        if runs.iter().all(PayrollRunRef::is_valid) {
            return Ok(runs);
        }
        tracing::error!("employee-service returned invalid payroll run row");
        Err(AppError::service_unavailable("UPSTREAM_UNREADABLE"))
    }
}
