use platform_core::gender::UserGender;
use std::collections::HashMap;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::profiles::{Profile, ProfileBatchClient, ProfileView};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSummary {
    pub user_id: Uuid,
    pub username: String,
    pub is_active: bool,
    pub name: String,
    pub nik: String,
    #[schema(value_type = UserGender)]
    pub gender: String,
    pub birth_place: String,
    pub birth_date: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub avatar_storage_key: Option<String>,
}

#[async_trait]
pub trait ProfileLookupPort: Send + Sync {
    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, ProfileSummary>, AppError>;
}

impl Profile for ProfileSummary {
    const VIEW: ProfileView = ProfileView::Full;

    fn user_id(&self) -> Uuid {
        self.user_id
    }
}

pub type HttpProfileLookup = ProfileBatchClient<ProfileSummary>;

#[async_trait]
impl ProfileLookupPort for HttpProfileLookup {
    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, ProfileSummary>, AppError> {
        Self::find_by_user_ids(self, user_ids).await
    }
}
