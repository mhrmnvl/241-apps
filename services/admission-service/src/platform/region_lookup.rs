use async_trait::async_trait;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
pub use service_clients::identity::IdentityClient as HttpRegionLookup;
use service_clients::identity::RegionRow;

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

    fn from_provider(raw: &str) -> Result<Self, AppError> {
        [Self::Province, Self::Regency, Self::District, Self::Village]
            .into_iter()
            .find(|level| level.as_str() == raw)
            .ok_or_else(|| {
                tracing::error!(
                    level = raw,
                    "identity-service returned an unknown region level"
                );
                AppError::service_unavailable("UPSTREAM_UNREADABLE")
            })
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

impl TryFrom<RegionRow> for RegionRef {
    type Error = AppError;

    fn try_from(region: RegionRow) -> Result<Self, Self::Error> {
        Ok(Self {
            level: RegionLevel::from_provider(&region.level)?,
            code: region.code,
            name: region.name,
            parent_code: region.parent_code,
        })
    }
}

#[async_trait]
pub trait RegionLookupPort: Send + Sync {
    async fn by_codes(&self, codes: &[String]) -> Result<Vec<RegionRef>, AppError>;
}

#[async_trait]
impl RegionLookupPort for HttpRegionLookup {
    async fn by_codes(&self, codes: &[String]) -> Result<Vec<RegionRef>, AppError> {
        let rows = self.regions_by_codes(codes).await?;
        rows.into_iter().map(RegionRef::try_from).collect()
    }
}
