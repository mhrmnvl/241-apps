use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Clone, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceListQuery {
    #[serde(default = "default_page")]
    pub page: i64,
    #[serde(default = "default_limit")]
    pub limit: i64,
    pub search: Option<String>,
    pub is_active: Option<bool>,
}

fn default_page() -> i64 {
    1
}

fn default_limit() -> i64 {
    10
}

impl ReferenceListQuery {
    pub fn normalized_page(&self) -> i64 {
        self.page.max(1)
    }

    pub fn normalized_limit(&self) -> i64 {
        self.limit.clamp(1, 100)
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReligionResponseDto {
    pub id: String,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BloodTypeResponseDto {
    pub id: String,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RegionNodeResponseDto {
    pub code: String,
    pub name: String,
    pub level: String,
    pub parent_code: Option<String>,
}
