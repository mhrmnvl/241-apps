use platform_core::ids::dedup_uuids;
use platform_core::profiles::{HasUserId, ProfileBatchClient, ProfileView};
use std::fmt;
use std::time::Duration;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub const PASSWORD_RESET_CHUNK_SIZE: usize = 25;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSummary {
    pub user_id: Uuid,
    pub name: String,
    #[serde(default)]
    pub gender: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub nik: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct IssuedCredential {
    pub user_id: Uuid,
    pub username: String,
    pub password: String,
}

impl fmt::Debug for IssuedCredential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IssuedCredential")
            .field("user_id", &self.user_id)
            .field("username", &self.username)
            .field("password", &"[REDACTED]")
            .finish()
    }
}

#[async_trait]
pub trait IdentityDirectoryPort: Send + Sync {
    async fn profiles_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<Vec<ProfileSummary>, AppError>;
    async fn find_user_id_by_nik(&self, nik: &str) -> Result<Option<Uuid>, AppError>;
    async fn reset_passwords(&self, user_ids: &[Uuid]) -> Result<Vec<IssuedCredential>, AppError>;
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UserIdsRequest<'a> {
    user_ids: &'a [Uuid],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AccountLookupWire {
    #[serde(default)]
    nik_owner_id: Option<Uuid>,
}

impl HasUserId for ProfileSummary {
    fn user_id(&self) -> Uuid {
        self.user_id
    }
}

pub struct HttpIdentityDirectory {
    client: ServiceClient,
    base_url: String,
    profiles: ProfileBatchClient<ProfileSummary>,
}

impl HttpIdentityDirectory {
    pub fn new(client: ServiceClient, base_url: String) -> Self {
        Self {
            profiles: ProfileBatchClient::new(
                client.clone(),
                base_url.clone(),
                ProfileView::Full,
                Duration::ZERO,
                0,
            ),
            client,
            base_url,
        }
    }
}

#[async_trait]
impl IdentityDirectoryPort for HttpIdentityDirectory {
    async fn profiles_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<Vec<ProfileSummary>, AppError> {
        let mut found = self.profiles.find_by_user_ids(user_ids).await?;
        Ok(user_ids.iter().filter_map(|id| found.remove(id)).collect())
    }

    async fn find_user_id_by_nik(&self, nik: &str) -> Result<Option<Uuid>, AppError> {
        let encoded =
            reqwest::Url::parse_with_params("http://localhost/accounts/lookup", &[("nik", nik)])
                .map_err(|_| AppError::bad_request("FIELD_INVALID").with("field", "nik"))?;
        let path = match encoded.query() {
            Some(q) => format!("/accounts/lookup?{q}"),
            None => "/accounts/lookup".to_owned(),
        };
        let resp: AccountLookupWire = self.client.get_data(&self.base_url, &path).await?;
        Ok(resp.nik_owner_id)
    }

    async fn reset_passwords(&self, user_ids: &[Uuid]) -> Result<Vec<IssuedCredential>, AppError> {
        let unique = dedup_uuids(user_ids.iter().copied());
        if unique.is_empty() {
            return Ok(Vec::new());
        }
        let mut issued = Vec::with_capacity(unique.len());
        for chunk in unique.chunks(PASSWORD_RESET_CHUNK_SIZE) {
            let batch: Vec<IssuedCredential> = self
                .client
                .post_data(
                    &self.base_url,
                    "/accounts/passwords/reset",
                    &UserIdsRequest { user_ids: chunk },
                )
                .await?;
            issued.extend(batch);
        }
        Ok(issued)
    }
}
