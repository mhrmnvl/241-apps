use platform_core::gender::UserGender;
use platform_core::profiles::{Profile, ProfileBatchClient, ProfileView};
use std::time::Duration;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use service_clients::identity::IdentityClient;
pub use service_clients::identity::IssuedCredential;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSummary {
    pub user_id: Uuid,
    pub name: String,
    #[serde(default)]
    #[schema(value_type = Option<UserGender>)]
    pub gender: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub nik: Option<String>,
}

#[async_trait]
pub trait IdentityDirectoryPort: Send + Sync {
    async fn profiles_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<Vec<ProfileSummary>, AppError>;
    async fn find_user_id_by_nik(&self, nik: &str) -> Result<Option<Uuid>, AppError>;
    async fn reset_passwords(
        &self,
        user_ids: &[Uuid],
        actor_id: Uuid,
    ) -> Result<Vec<IssuedCredential>, AppError>;
}

impl Profile for ProfileSummary {
    const VIEW: ProfileView = ProfileView::Full;

    fn user_id(&self) -> Uuid {
        self.user_id
    }
}

pub struct HttpIdentityDirectory {
    identity: IdentityClient,
    profiles: ProfileBatchClient<ProfileSummary>,
}

impl HttpIdentityDirectory {
    pub fn new(client: ServiceClient, base_url: String) -> Self {
        Self {
            profiles: ProfileBatchClient::new(client.clone(), base_url.clone(), Duration::ZERO),
            identity: IdentityClient::new(client, base_url),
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
        Ok(self
            .identity
            .find_account(None, Some(nik))
            .await?
            .nik_owner_id)
    }

    async fn reset_passwords(
        &self,
        user_ids: &[Uuid],
        actor_id: Uuid,
    ) -> Result<Vec<IssuedCredential>, AppError> {
        self.identity.reset_passwords(user_ids, actor_id).await
    }
}
