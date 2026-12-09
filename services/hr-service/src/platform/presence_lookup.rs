use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MonthlyPresenceSummary {
    pub user_id: Uuid,
    pub present_days: i32,
    pub absent_days: i32,
    pub late_count: i32,
    pub late_minutes: i32,
    pub early_leave_count: i32,
    pub leave_days: i32,
    pub official_duty_days: i32,
}

impl MonthlyPresenceSummary {
    fn has_valid_counts(&self) -> bool {
        self.present_days >= 0
            && self.absent_days >= 0
            && self.late_count >= 0
            && self.late_minutes >= 0
            && self.early_leave_count >= 0
            && self.leave_days >= 0
            && self.official_duty_days >= 0
    }
}

#[derive(Deserialize)]
struct PeriodClosedResponse {
    closed: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MonthlySummaryRequest<'a> {
    user_ids: &'a [Uuid],
    year: i32,
    month: i32,
}

#[async_trait]
pub trait PresenceLookupPort: Send + Sync {
    async fn is_period_closed(&self, year: i32, month: i32) -> Result<bool, AppError>;
    async fn summarize_month(
        &self,
        user_ids: &[Uuid],
        year: i32,
        month: i32,
    ) -> Result<Vec<MonthlyPresenceSummary>, AppError>;
}

pub struct HttpPresenceLookup {
    client: ServiceClient,
    base_url: String,
}

impl HttpPresenceLookup {
    pub fn new(client: ServiceClient, base_url: impl Into<String>) -> Self {
        Self {
            client,
            base_url: base_url.into(),
        }
    }
}

#[async_trait]
impl PresenceLookupPort for HttpPresenceLookup {
    async fn is_period_closed(&self, year: i32, month: i32) -> Result<bool, AppError> {
        let path = format!("/presence/periods/{year}/{month}/closed");
        let resp: PeriodClosedResponse = self.client.get_data(&self.base_url, &path).await?;
        Ok(resp.closed)
    }

    async fn summarize_month(
        &self,
        user_ids: &[Uuid],
        year: i32,
        month: i32,
    ) -> Result<Vec<MonthlyPresenceSummary>, AppError> {
        if user_ids.is_empty() {
            return Ok(Vec::new());
        }
        let rows: Vec<MonthlyPresenceSummary> = self
            .client
            .post_data(
                &self.base_url,
                "/daily-presences/monthly-summary",
                &MonthlySummaryRequest {
                    user_ids,
                    year,
                    month,
                },
            )
            .await?;
        if rows.iter().any(|row| !row.has_valid_counts()) {
            tracing::error!("presence monthly summary contained negative count");
            return Err(AppError::service_unavailable(
                "Respons layanan presensi tidak valid",
            ));
        }
        Ok(rows)
    }
}
