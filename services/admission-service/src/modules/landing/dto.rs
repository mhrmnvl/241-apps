use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use super::domain::{
    LandingImagePurpose, LandingImageRow, LandingOverview, LandingPublishedSections,
    LandingSectionKey,
};
use super::schemas::{
    ClosingSection, FaqSection, HeroSection, InfoSection, LifeSection, StepsSection, StoriesSection,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LandingSectionsDto {
    #[schema(value_type = HeroSection)]
    pub hero: Value,
    #[schema(value_type = LifeSection)]
    pub life: Value,
    #[schema(value_type = InfoSection)]
    pub info: Value,
    #[schema(value_type = StepsSection)]
    pub steps: Value,
    #[schema(value_type = FaqSection)]
    pub faq: Value,
    #[schema(value_type = StoriesSection)]
    pub stories: Value,
    #[schema(value_type = ClosingSection)]
    pub closing: Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LandingPublishedDto {
    #[serde(flatten)]
    pub sections: LandingSectionsDto,
    pub default_sections: Vec<LandingSectionKey>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LandingDraftSectionsDto {
    #[schema(value_type = Option<HeroSection>)]
    pub hero: Option<Value>,
    #[schema(value_type = Option<LifeSection>)]
    pub life: Option<Value>,
    #[schema(value_type = Option<InfoSection>)]
    pub info: Option<Value>,
    #[schema(value_type = Option<StepsSection>)]
    pub steps: Option<Value>,
    #[schema(value_type = Option<FaqSection>)]
    pub faq: Option<Value>,
    #[schema(value_type = Option<StoriesSection>)]
    pub stories: Option<Value>,
    #[schema(value_type = Option<ClosingSection>)]
    pub closing: Option<Value>,
}

impl From<LandingPublishedSections> for LandingDraftSectionsDto {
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
    pub sections: LandingDraftSectionsDto,
    pub defaults: LandingSectionsDto,
    pub has_unpublished_changes: bool,
    pub published_at: Option<Timestamp>,
}

impl LandingDraftOverviewDto {
    pub(super) fn new(overview: LandingOverview, defaults: LandingSectionsDto) -> Self {
        Self {
            sections: LandingDraftSectionsDto::from(overview.sections),
            defaults,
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
