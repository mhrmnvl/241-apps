mod types;

use platform_core::error::AppError;
use platform_core::service_client::{Page, ServiceClient};
use serde::Serialize;
use uuid::Uuid;

pub use types::*;

use crate::provider::{Provider, with_query};
use crate::{MAX_BATCH_IDS, fetch_in_batches};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UserIds {
    user_ids: Vec<Uuid>,
}

pub struct AdmissionClient {
    provider: Provider,
}

impl AdmissionClient {
    pub fn new(client: ServiceClient, base_url: impl Into<String>) -> Self {
        Self {
            provider: Provider::new(client, base_url),
        }
    }

    pub async fn applications_page(
        &self,
        query: &AdmissionSearchQuery,
        page: i64,
        limit: i64,
    ) -> Result<Page<AdmissionApplicationRef>, AppError> {
        let search = query.search.as_deref().filter(|text| !text.is_empty());
        let path = with_query(
            "/admissions/internal/applications",
            &[
                ("search", search.map(str::to_owned)),
                (
                    "status",
                    query.status.map(|status| status.as_str().to_owned()),
                ),
                ("waveId", query.wave_id.map(|id| id.to_string())),
            ],
        );
        self.provider.page(&path, page, limit).await
    }

    pub async fn applications_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<Vec<AdmissionApplicationRef>, AppError> {
        fetch_in_batches(user_ids, MAX_BATCH_IDS, |user_ids| {
            self.provider.post(
                "/admissions/internal/applications/by-users",
                UserIds { user_ids },
            )
        })
        .await
    }

    pub async fn payments(
        &self,
        query: &AdmissionPaymentsQuery,
    ) -> Result<Vec<AdmissionPaymentRef>, AppError> {
        let statuses: Vec<&str> = query
            .statuses
            .iter()
            .map(|status| status.as_str())
            .collect();
        let path = with_query(
            "/admissions/internal/payments",
            &[
                (
                    "statuses",
                    (!statuses.is_empty()).then(|| statuses.join(",")),
                ),
                ("limit", query.limit.map(|limit| limit.to_string())),
            ],
        );
        self.provider.get(&path).await
    }
}
