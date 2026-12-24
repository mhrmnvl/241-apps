mod accounts;
mod types;

use platform_core::cache::TtlCache;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::Serialize;
use uuid::Uuid;

pub use types::*;

use crate::academic::OptionSummary;
use crate::provider::Provider;
use crate::{MAX_BATCH_IDS, REFERENCE_TTL, fetch_in_batches};

pub struct IdentityClient {
    provider: Provider,
    school_profile: TtlCache<(), Option<SchoolIdentitySnapshot>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UserIds {
    user_ids: Vec<Uuid>,
}

#[derive(Serialize)]
struct RegionCodes<'a> {
    codes: Vec<&'a str>,
}

impl IdentityClient {
    pub fn new(client: ServiceClient, base_url: impl Into<String>) -> Self {
        Self {
            provider: Provider::new(client, base_url),
            school_profile: TtlCache::new(REFERENCE_TTL, 1),
        }
    }

    pub async fn school_profile(&self) -> Result<Option<SchoolIdentitySnapshot>, AppError> {
        self.provider.get("/school-units/profile").await
    }

    pub async fn school_profile_cached(&self) -> Result<Option<SchoolIdentitySnapshot>, AppError> {
        self.school_profile
            .get_or_fetch((), self.school_profile())
            .await
    }

    pub async fn required_school_profile(&self) -> Result<SchoolIdentitySnapshot, AppError> {
        self.school_profile_cached()
            .await?
            .ok_or_else(|| AppError::not_found("SCHOOL_UNIT_NOT_SET_UP"))
    }

    pub async fn active_religions(&self) -> Result<Vec<OptionSummary>, AppError> {
        self.provider.get("/religions/active").await
    }

    pub async fn religions_by_ids(&self, ids: &[Uuid]) -> Result<Vec<OptionSummary>, AppError> {
        self.provider.by_ids("/religions/by-ids", ids).await
    }

    pub async fn regions_by_codes(&self, codes: &[String]) -> Result<Vec<RegionRow>, AppError> {
        let codes: Vec<&str> = codes.iter().map(String::as_str).collect();
        fetch_in_batches(&codes, MAX_BATCH_IDS, |codes| {
            self.provider
                .post("/regions/by-codes", RegionCodes { codes })
        })
        .await
    }

    pub async fn user_ids_by_role(&self, role_code: &str) -> Result<Vec<Uuid>, AppError> {
        let code = platform_core::text::uri_encode(role_code);
        self.provider
            .get(&format!("/profiles/by-role/{code}"))
            .await
    }

    pub async fn addresses_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<Vec<UserAddresses>, AppError> {
        fetch_in_batches(user_ids, MAX_BATCH_IDS, |user_ids| {
            self.provider
                .post("/addresses/by-user-ids", UserIds { user_ids })
        })
        .await
    }
}
