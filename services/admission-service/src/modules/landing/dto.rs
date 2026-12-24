use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use super::domain::{
    LandingImagePurpose, LandingImageRow, LandingOverview, LandingPublishedSections,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LandingPublishedDto {
    #[schema(value_type = Option<Object>)]
    pub hero: Option<Value>,
    #[schema(value_type = Option<Object>)]
    pub life: Option<Value>,
    #[schema(value_type = Option<Object>)]
    pub info: Option<Value>,
    #[schema(value_type = Option<Object>)]
    pub steps: Option<Value>,
    #[schema(value_type = Option<Object>)]
    pub faq: Option<Value>,
    #[schema(value_type = Option<Object>)]
    pub stories: Option<Value>,
    #[schema(value_type = Option<Object>)]
    pub closing: Option<Value>,
}

impl From<LandingPublishedSections> for LandingPublishedDto {
    fn from(s: LandingPublishedSections) -> Self {
        Self {
            hero: s.hero,
            life: s.life,
            info: s.info,
            steps: s.steps,
            faq: s.faq,
            stories: s.stories,
            closing: s.closing,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LandingDraftOverviewDto {
    pub sections: LandingPublishedDto,
    pub has_unpublished_changes: bool,
    pub published_at: Option<Timestamp>,
}

impl From<LandingOverview> for LandingDraftOverviewDto {
    fn from(overview: LandingOverview) -> Self {
        Self {
            sections: LandingPublishedDto::from(overview.sections),
            has_unpublished_changes: overview.has_unpublished_changes,
            published_at: overview.published_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LandingImageDto {
    pub id: Uuid,
    pub width: i32,
    pub height: i32,
    pub size_bytes: i32,
}

impl From<LandingImageRow> for LandingImageDto {
    fn from(row: LandingImageRow) -> Self {
        Self {
            id: row.id,
            width: row.width,
            height: row.height,
            size_bytes: row.size_bytes,
        }
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveLandingSectionRequest {
    #[schema(value_type = Object)]
    pub content: Value,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[expect(dead_code, reason = "multipart schema for OpenAPI generation")]
pub(crate) struct LandingImageUploadForm {
    pub purpose: LandingImagePurpose,
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}
