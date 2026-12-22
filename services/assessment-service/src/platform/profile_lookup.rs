use platform_core::ids::dedup_uuids;
use platform_core::profiles::{HasUserId, ProfileBatchClient, ProfileView};
use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::http_helpers::encode_segment;

const BATCH_LIMIT: usize = 200;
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
    async fn find_addresses_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, String>, AppError>;
}

impl HasUserId for ProfileSummary {
    fn user_id(&self) -> Uuid {
        self.user_id
    }
}

pub struct HttpProfileLookup {
    client: ServiceClient,
    base_url: String,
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
            profiles: ProfileBatchClient::new(
                client.clone(),
                base_url.clone(),
                ProfileView::Full,
                ttl,
                max_entries,
            ),
            client,
            base_url,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UserIdsRequest<'a> {
    user_ids: &'a [Uuid],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AddressRowWire {
    street: String,
    rt: String,
    rw: String,
    village: String,
    district: String,
    city: String,
    province: String,
    postal_code: String,
    is_primary: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AddressesForUserWire {
    user_id: Uuid,
    addresses: Vec<AddressRowWire>,
}

fn format_address(addr: &AddressRowWire) -> String {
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
        let encoded = encode_segment(trimmed);
        self.client
            .get_data(&self.base_url, &format!("/profiles/by-role/{encoded}"))
            .await
    }

    async fn find_addresses_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, String>, AppError> {
        let unique = dedup_uuids(user_ids.iter().copied());
        if unique.is_empty() {
            return Ok(HashMap::new());
        }
        let mut out = HashMap::with_capacity(unique.len());
        for chunk in unique.chunks(BATCH_LIMIT) {
            let entries: Vec<AddressesForUserWire> = self
                .client
                .post_data(
                    &self.base_url,
                    "/addresses/by-user-ids",
                    &UserIdsRequest { user_ids: chunk },
                )
                .await?;
            for entry in entries {
                if let Some(chosen) = entry
                    .addresses
                    .iter()
                    .find(|addr| addr.is_primary)
                    .or_else(|| entry.addresses.first())
                {
                    out.insert(entry.user_id, format_address(chosen));
                }
            }
        }
        Ok(out)
    }
}
