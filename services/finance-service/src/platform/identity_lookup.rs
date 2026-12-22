use platform_core::ids::dedup_uuids;
use std::collections::HashMap;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

const PROFILE_BATCH_LIMIT: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolProfileRef {
    pub name: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub nsm: Option<String>,
    #[serde(default)]
    pub npsn: Option<String>,
    #[serde(default)]
    pub address: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonProfileRef {
    pub user_id: Uuid,
    pub name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchProfilesRequest<'a> {
    user_ids: &'a [Uuid],
}

#[async_trait]
pub trait IdentityLookupPort: Send + Sync {
    async fn get_school_profile(&self) -> Result<Option<SchoolProfileRef>, AppError>;
    async fn resolve_profiles(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, PersonProfileRef>, AppError>;
}

pub struct HttpIdentityLookup {
    client: ServiceClient,
    base_url: String,
}

impl HttpIdentityLookup {
    pub fn new(client: ServiceClient, base_url: impl Into<String>) -> Self {
        Self {
            client,
            base_url: base_url.into(),
        }
    }
}

#[async_trait]
impl IdentityLookupPort for HttpIdentityLookup {
    async fn get_school_profile(&self) -> Result<Option<SchoolProfileRef>, AppError> {
        self.client
            .get_data(&self.base_url, "/school-units/profile")
            .await
    }

    async fn resolve_profiles(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, PersonProfileRef>, AppError> {
        let unique = dedup_uuids(user_ids.iter().copied());
        if unique.is_empty() {
            return Ok(HashMap::new());
        }
        let mut resolved = HashMap::with_capacity(unique.len());
        for chunk in unique.chunks(PROFILE_BATCH_LIMIT) {
            let body = BatchProfilesRequest { user_ids: chunk };
            let rows: Vec<PersonProfileRef> = self
                .client
                .post_data(&self.base_url, "/profiles/batch", &body)
                .await?;
            for row in rows {
                resolved.insert(row.user_id, row);
            }
        }
        Ok(resolved)
    }
}
