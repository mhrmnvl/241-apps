use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::platform::build_path_with_query;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PayrollRunKind {
    Original,
    Adjustment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PayrollRunStatus {
    Draft,
    Submitted,
    Approved,
}

impl PayrollRunStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Submitted => "SUBMITTED",
            Self::Approved => "APPROVED",
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct PayrollRunsQuery {
    pub year: Option<i32>,
    pub status: Option<PayrollRunStatus>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PayrollRunTotalsRef {
    pub employee_count: i64,
    pub gross: i64,
    pub deductions: i64,
    pub net: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PayrollRunRef {
    pub id: Uuid,
    pub year: i32,
    pub month: i32,
    pub kind: PayrollRunKind,
    pub sequence: i32,
    pub status: PayrollRunStatus,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub approved_at: Option<String>,
    pub created_at: String,
    pub totals: PayrollRunTotalsRef,
}

impl PayrollRunRef {
    fn is_valid(&self) -> bool {
        self.year >= 1
            && (1..=12).contains(&self.month)
            && self.sequence >= 1
            && self.totals.employee_count >= 0
    }
}

#[async_trait]
pub trait PayrollRunsPort: Send + Sync {
    async fn list_runs(&self, query: &PayrollRunsQuery) -> Result<Vec<PayrollRunRef>, AppError>;
}

pub struct HttpPayrollRuns {
    client: ServiceClient,
    base_url: String,
}

impl HttpPayrollRuns {
    pub fn new(client: ServiceClient, base_url: impl Into<String>) -> Self {
        Self {
            client,
            base_url: base_url.into(),
        }
    }
}

#[async_trait]
impl PayrollRunsPort for HttpPayrollRuns {
    async fn list_runs(&self, query: &PayrollRunsQuery) -> Result<Vec<PayrollRunRef>, AppError> {
        let mut params = Vec::new();
        if let Some(year) = query.year {
            params.push(("year", year.to_string()));
        }
        if let Some(status) = query.status {
            params.push(("status", status.as_str().to_owned()));
        }
        let path = build_path_with_query("/payroll/internal/runs", &params);
        let rows: Vec<PayrollRunRef> = self.client.get_data(&self.base_url, &path).await?;
        if rows.iter().any(|row| !row.is_valid()) {
            tracing::error!("hr-service returned invalid payroll run row");
            return Err(AppError::service_unavailable(
                "Respons layanan penggajian tidak valid",
            ));
        }
        Ok(rows)
    }
}
