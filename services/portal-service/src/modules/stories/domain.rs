use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::shared::content::table::PublicationDto;
use crate::shared::content::text::{validate_line, validate_paragraphs};
use crate::shared::visibility::ContentStatus;

const MAX_BODY: usize = 1000;
const MAX_NAME: usize = 100;
const MAX_DETAIL: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum StoryKind {
    Student,
    Parent,
    Alumni,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoryAdminDto {
    pub id: Uuid,
    pub kind: StoryKind,
    pub body: String,
    pub name: String,
    pub detail: String,
    #[serde(flatten)]
    pub publication: PublicationDto,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoryDto {
    pub id: Uuid,
    pub kind: StoryKind,
    pub body: String,
    pub name: String,
    pub detail: String,
    pub published_at: Timestamp,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateStoryRequest {
    pub kind: StoryKind,
    pub body: String,
    pub name: String,
    pub detail: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateStoryRequest {
    pub version: i32,
    pub kind: Option<StoryKind>,
    pub body: Option<String>,
    pub name: Option<String>,
    pub detail: Option<String>,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoryListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub kind: Option<StoryKind>,
    pub status: Option<ContentStatus>,
    pub include_deleted: Option<bool>,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublicStoryListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub kind: Option<StoryKind>,
}

impl CreateStoryRequest {
    pub(crate) fn validate(self) -> Result<Self, AppError> {
        Ok(Self {
            kind: self.kind,
            body: validate_paragraphs(&self.body, MAX_BODY, "storyBody")?,
            name: validate_line(&self.name, MAX_NAME, "storyName")?,
            detail: validate_line(&self.detail, MAX_DETAIL, "storyDetail")?,
        })
    }
}

impl UpdateStoryRequest {
    pub(crate) fn merge_into(self, current: StoryAdminDto) -> CreateStoryRequest {
        CreateStoryRequest {
            kind: self.kind.unwrap_or(current.kind),
            body: self.body.unwrap_or(current.body),
            name: self.name.unwrap_or(current.name),
            detail: self.detail.unwrap_or(current.detail),
        }
    }
}
