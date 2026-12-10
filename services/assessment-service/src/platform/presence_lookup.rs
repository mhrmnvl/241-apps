use async_trait::async_trait;
use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::http_helpers::dedup_uuids;

const PRESENCE_BATCH_LIMIT: usize = 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PresenceDayStatus {
    Present,
    Late,
    Absent,
    OnLeave,
    OfficialDuty,
    Holiday,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GateSuggestion {
    pub user_id: Uuid,
    pub status: PresenceDayStatus,
    #[serde(default)]
    pub check_in_at: Option<DateTime<Utc>>,
    pub late_minutes: i32,
}

#[async_trait]
pub trait PresenceLookupPort: Send + Sync {
    async fn find_by_users_and_date(
        &self,
        user_ids: &[Uuid],
        date: DateTime<Utc>,
    ) -> Result<Vec<GateSuggestion>, AppError>;
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ByUsersRequest<'a> {
    user_ids: &'a [Uuid],
    date: DateTime<Utc>,
}

pub struct HttpPresenceLookup {
    client: ServiceClient,
    base_url: String,
}

impl HttpPresenceLookup {
    pub fn new(client: ServiceClient, base_url: String) -> Self {
        Self { client, base_url }
    }
}

#[async_trait]
impl PresenceLookupPort for HttpPresenceLookup {
    async fn find_by_users_and_date(
        &self,
        user_ids: &[Uuid],
        date: DateTime<Utc>,
    ) -> Result<Vec<GateSuggestion>, AppError> {
        let unique = dedup_uuids(user_ids);
        if unique.is_empty() {
            return Ok(Vec::new());
        }
        let mut rows = Vec::with_capacity(unique.len());
        for chunk in unique.chunks(PRESENCE_BATCH_LIMIT) {
            let batch: Vec<GateSuggestion> = self
                .client
                .post_data(
                    &self.base_url,
                    "/daily-presences/by-users",
                    &ByUsersRequest {
                        user_ids: chunk,
                        date,
                    },
                )
                .await?;
            rows.extend(batch);
        }
        Ok(rows)
    }
}
