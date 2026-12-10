use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};

use crate::platform::{dedup_strings, normalize_base_url};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RegionLevel {
    Province,
    Regency,
    District,
    Village,
}

impl RegionLevel {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Province => "PROVINCE",
            Self::Regency => "REGENCY",
            Self::District => "DISTRICT",
            Self::Village => "VILLAGE",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegionRef {
    pub code: String,
    pub name: String,
    pub level: RegionLevel,
    #[serde(default)]
    pub parent_code: Option<String>,
}

#[derive(Serialize)]
struct CodesRequest<'a> {
    codes: &'a [String],
}

#[async_trait]
pub trait RegionLookupPort: Send + Sync {
    async fn by_codes(&self, codes: &[String]) -> Result<Vec<RegionRef>, AppError>;
}

pub struct HttpRegionLookup {
    client: ServiceClient,
    identity_url: String,
}

impl HttpRegionLookup {
    pub fn new(client: ServiceClient, identity_url: impl Into<String>) -> Self {
        Self {
            client,
            identity_url: normalize_base_url(&identity_url.into()),
        }
    }
}

#[async_trait]
impl RegionLookupPort for HttpRegionLookup {
    async fn by_codes(&self, codes: &[String]) -> Result<Vec<RegionRef>, AppError> {
        let unique = dedup_strings(codes);
        if unique.is_empty() {
            return Ok(Vec::new());
        }
        self.client
            .post_data(
                &self.identity_url,
                "/regions/by-codes",
                &CodesRequest { codes: &unique },
            )
            .await
    }
}
