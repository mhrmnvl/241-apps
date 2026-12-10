use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReportCardAverage {
    pub enrollment_id: Uuid,
    #[serde(default)]
    pub total_average: Option<f64>,
}

#[async_trait]
pub trait ReportCardLookupPort: Send + Sync {
    async fn find_averages_by_enrollment_ids(
        &self,
        enrollment_ids: &[Uuid],
    ) -> Result<Vec<ReportCardAverage>, AppError>;
}

pub struct HttpReportCardLookup {
    client: ServiceClient,
    base_url: String,
}

impl HttpReportCardLookup {
    pub fn new(client: ServiceClient, base_url: String) -> Self {
        Self { client, base_url }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AveragesRequest<'a> {
    enrollment_ids: &'a [Uuid],
}

#[async_trait]
impl ReportCardLookupPort for HttpReportCardLookup {
    async fn find_averages_by_enrollment_ids(
        &self,
        enrollment_ids: &[Uuid],
    ) -> Result<Vec<ReportCardAverage>, AppError> {
        if enrollment_ids.is_empty() {
            return Ok(Vec::new());
        }
        self.client
            .post_data(
                &self.base_url,
                "/report-cards/averages",
                &AveragesRequest { enrollment_ids },
            )
            .await
    }
}
