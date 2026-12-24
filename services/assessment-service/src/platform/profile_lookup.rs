use platform_core::profiles::{Profile, ProfileBatchClient, ProfileView};
use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use service_clients::identity::{IdentityClient, SchoolIdentitySnapshot, UserAddress};
use utoipa::ToSchema;
use uuid::Uuid;

const DEFAULT_MAX_ENTRIES: usize = 2_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSummary {
    pub user_id: Uuid,
    pub username: String,
    pub is_active: bool,
    pub name: String,
    pub gender: String,
    pub nik: String,
    #[serde(default)]
    pub avatar_storage_key: Option<String>,
    pub birth_place: String,
    pub birth_date: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub religion_name: Option<String>,
}

#[async_trait]
pub trait ProfileLookupPort: Send + Sync {
    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, ProfileSummary>, AppError>;
    async fn find_user_ids_by_role(&self, role_code: &str) -> Result<Vec<Uuid>, AppError>;
    async fn find_school(&self) -> Result<SchoolIdentitySnapshot, AppError>;
    async fn find_addresses_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, String>, AppError>;
}

impl Profile for ProfileSummary {
    const VIEW: ProfileView = ProfileView::Full;

    fn user_id(&self) -> Uuid {
        self.user_id
    }
}

pub struct HttpProfileLookup {
    identity: IdentityClient,
    profiles: ProfileBatchClient<ProfileSummary>,
}

impl HttpProfileLookup {
    pub fn new(client: ServiceClient, base_url: String, ttl: Duration) -> Self {
        Self::with_max_entries(client, base_url, ttl, DEFAULT_MAX_ENTRIES)
    }

    pub fn with_max_entries(
        client: ServiceClient,
        base_url: String,
        ttl: Duration,
        max_entries: usize,
    ) -> Self {
        Self {
            profiles: ProfileBatchClient::with_max_entries(
                client.clone(),
                base_url.clone(),
                ttl,
                max_entries,
            ),
            identity: IdentityClient::new(client, base_url),
        }
    }
}

fn format_address(addr: &UserAddress) -> String {
    let rt = addr.rt.trim();
    let rw = addr.rw.trim();
    let rt_rw = if rt.is_empty() && rw.is_empty() {
        String::new()
    } else {
        format!("RT {rt}/RW {rw}")
    };
    [
        addr.street.as_str(),
        rt_rw.as_str(),
        addr.village.as_str(),
        addr.district.as_str(),
        addr.city.as_str(),
        addr.province.as_str(),
        addr.postal_code.as_str(),
    ]
    .into_iter()
    .map(str::trim)
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join(", ")
}

#[async_trait]
impl ProfileLookupPort for HttpProfileLookup {
    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, ProfileSummary>, AppError> {
        self.profiles.find_by_user_ids(user_ids).await
    }

    async fn find_user_ids_by_role(&self, role_code: &str) -> Result<Vec<Uuid>, AppError> {
        let trimmed = role_code.trim();
        if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
            return Ok(Vec::new());
        }
        self.identity.user_ids_by_role(trimmed).await
    }

    async fn find_school(&self) -> Result<SchoolIdentitySnapshot, AppError> {
        self.identity.required_school_profile().await
    }

    async fn find_addresses_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, String>, AppError> {
        let found = self.identity.addresses_by_user_ids(user_ids).await?;
        Ok(found
            .iter()
            .filter_map(|entry| {
                let primary = entry.addresses.iter().find(|address| address.is_primary);
                let chosen = primary.or_else(|| entry.addresses.first())?;
                Some((entry.user_id, format_address(chosen)))
            })
            .collect())
    }
}
