use chrono::{DateTime, Utc};
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::models::AnnouncementScope;
use crate::shared::visibility::{ContentStatus, PostType};

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreatePostInput {
    #[serde(rename = "type")]
    pub post_type: PostType,
    pub title: String,
    pub summary: String,
    pub body: String,
    pub cover_file_id: Option<Uuid>,
    pub cover_alt_text: Option<String>,
    pub category_id: Option<Uuid>,
    pub expires_at: Option<DateTime<Utc>>,
    pub attachment_file_id: Option<Uuid>,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdatePostInput {
    pub version: i32,
    pub title: Option<String>,
    pub slug: Option<String>,
    pub summary: Option<String>,
    pub body: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub cover_file_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub cover_alt_text: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub category_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<DateTime<Utc>>)]
    pub expires_at: PatchField<DateTime<Utc>>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub attachment_file_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub meta_title: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub meta_description: PatchField<String>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VersionInput {
    pub version: i32,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublishPostInput {
    pub version: i32,
    pub scheduled_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PinPostInput {
    pub version: i32,
    pub pinned: bool,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdminPostListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    #[serde(rename = "type")]
    pub post_type: Option<PostType>,
    pub status: Option<ContentStatus>,
    pub category_id: Option<Uuid>,
    pub search: Option<String>,
    pub include_deleted: Option<bool>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublicPostListQuery {
    #[serde(rename = "type")]
    pub post_type: PostType,
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub category_slug: Option<String>,
    pub tag_slug: Option<String>,
    pub scope: Option<AnnouncementScope>,
    pub search: Option<String>,
}

pub(crate) struct ValidatedPostCreate {
    pub post_type: PostType,
    pub title: String,
    pub base_slug: String,
    pub summary: String,
    pub body: String,
    pub cover_file_id: Option<Uuid>,
    pub cover_alt_text: Option<String>,
    pub category_id: Option<Uuid>,
    pub expires_at: Option<DateTime<Utc>>,
    pub attachment_file_id: Option<Uuid>,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub tags: Vec<String>,
}

pub(crate) struct ValidatedPostUpdate {
    pub version: i32,
    pub title: Option<String>,
    pub slug: Option<String>,
    pub summary: Option<String>,
    pub body: Option<String>,
    pub cover_file_id: PatchField<Uuid>,
    pub cover_alt_text: PatchField<String>,
    pub category_id: PatchField<Uuid>,
    pub expires_at: PatchField<DateTime<Utc>>,
    pub attachment_file_id: PatchField<Uuid>,
    pub meta_title: PatchField<String>,
    pub meta_description: PatchField<String>,
    pub tags: Option<Vec<String>>,
}
