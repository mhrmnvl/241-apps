use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::provider::Provider;
use crate::{MAX_BATCH_IDS, fetch_in_batches};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PresenceDayStatus {
    Present,
    Late,
    Absent,
    OnLeave,
    OfficialDuty,
    NotExpected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GateSuggestion {
    pub user_id: Uuid,
    pub status: PresenceDayStatus,
    #[serde(default)]
    pub check_in_at: Option<Timestamp>,
    pub late_minutes: i32,
}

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

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DayOfUsers {
    user_ids: Vec<Uuid>,
    date: Timestamp,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MonthOfUsers {
    user_ids: Vec<Uuid>,
    year: i32,
    month: i32,
}

#[derive(Deserialize)]
struct Closed {
    closed: bool,
}

pub struct PresenceClient {
    provider: Provider,
}

impl PresenceClient {
    pub fn new(client: ServiceClient, base_url: impl Into<String>) -> Self {
        Self {
            provider: Provider::new(client, base_url),
        }
    }

    pub async fn day_of_users(
        &self,
        user_ids: &[Uuid],
        date: Timestamp,
    ) -> Result<Vec<GateSuggestion>, AppError> {
        fetch_in_batches(user_ids, MAX_BATCH_IDS, |user_ids| {
            self.provider
                .post("/daily-presences/by-users", DayOfUsers { user_ids, date })
        })
        .await
    }

    pub async fn month_of_users(
        &self,
        user_ids: &[Uuid],
        year: i32,
        month: i32,
    ) -> Result<Vec<MonthlyPresenceSummary>, AppError> {
        fetch_in_batches(user_ids, MAX_BATCH_IDS, |user_ids| {
            let body = MonthOfUsers {
                user_ids,
                year,
                month,
            };
            self.provider
                .post_nested("/daily-presences/monthly-summary", body)
        })
        .await
    }

    pub async fn is_period_closed(&self, year: i32, month: i32) -> Result<bool, AppError> {
        let answer: Closed = self
            .provider
            .get(&format!("/presence/periods/{year}/{month}/closed"))
            .await?;
        Ok(answer.closed)
    }
}
