use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::taxonomy::{PostCategoryRefDto, PostTagRefDto};
use crate::shared::visibility::{ContentStatus, PostType};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum AnnouncementScope {
    #[default]
    Active,
    Archive,
}

impl AnnouncementScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Archive => "archive",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PostSummaryDto {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub post_type: PostType,
    pub title: String,
    pub slug: String,
    pub summary: String,
    pub cover_image_url: Option<String>,
    pub cover_alt_text: Option<String>,
    pub category: Option<PostCategoryRefDto>,
    pub author_name: String,
    pub published_at: DateTime<Utc>,
    pub is_pinned: bool,
    pub tags: Vec<PostTagRefDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PostDetailDto {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub post_type: PostType,
    pub title: String,
    pub slug: String,
    pub summary: String,
    pub body: String,
    pub cover_image_url: Option<String>,
    pub cover_alt_text: Option<String>,
    pub category: Option<PostCategoryRefDto>,
    pub author_name: String,
    pub published_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub attachment_url: Option<String>,
    pub meta_title: String,
    pub meta_description: String,
    pub tags: Vec<PostTagRefDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PostAdminSummaryDto {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub post_type: PostType,
    pub title: String,
    pub slug: String,
    pub status: ContentStatus,
    pub category: Option<PostCategoryRefDto>,
    pub author_name: String,
    pub published_at: Option<DateTime<Utc>>,
    pub pinned_at: Option<DateTime<Utc>>,
    pub version: i32,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PostAdminDetailDto {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub post_type: PostType,
    pub title: String,
    pub slug: String,
    pub summary: String,
    pub body: String,
    pub cover_file_id: Option<Uuid>,
    pub cover_alt_text: Option<String>,
    pub cover_image_url: Option<String>,
    pub category: Option<PostCategoryRefDto>,
    pub status: ContentStatus,
    pub published_at: Option<DateTime<Utc>>,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub attachment_file_id: Option<Uuid>,
    pub pinned_at: Option<DateTime<Utc>>,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub tags: Vec<PostTagRefDto>,
    pub author_id: Uuid,
    pub author_name: String,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostMetaRecord {
    pub title: String,
    pub description: String,
    pub cover_file_id: Option<Uuid>,
    pub published_at: DateTime<Utc>,
}
