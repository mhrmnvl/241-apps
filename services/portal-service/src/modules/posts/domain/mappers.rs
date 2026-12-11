use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::models::{PostAdminDetailDto, PostAdminSummaryDto, PostDetailDto, PostSummaryDto};
use crate::modules::taxonomy::{PostCategoryRefDto, PostTagRefDto};
use crate::shared::visibility::{ContentStatus, PUBLIC_MEDIA_PATH, PostType};

#[derive(Debug, Clone)]
pub(crate) struct PostRecord {
    pub id: Uuid,
    pub post_type: PostType,
    pub title: String,
    pub slug: String,
    pub summary: String,
    pub body: String,
    pub cover_file_id: Option<Uuid>,
    pub cover_alt_text: Option<String>,
    pub category_id: Option<Uuid>,
    pub category: Option<PostCategoryRefDto>,
    pub status: ContentStatus,
    pub published_at: Option<DateTime<Utc>>,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub attachment_file_id: Option<Uuid>,
    pub pinned_at: Option<DateTime<Utc>>,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub author_id: Uuid,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

pub(crate) fn media_url(file_id: Option<Uuid>) -> Option<String> {
    file_id.map(|id| format!("{PUBLIC_MEDIA_PATH}/{id}"))
}

fn non_blank_or(preferred: Option<String>, fallback: String) -> String {
    preferred
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback)
}

pub(crate) fn to_summary_dto(
    row: PostRecord,
    author_name: String,
    tags: Vec<PostTagRefDto>,
) -> PostSummaryDto {
    let published_at = row.published_at.unwrap_or(row.updated_at);
    PostSummaryDto {
        id: row.id,
        post_type: row.post_type,
        title: row.title,
        slug: row.slug,
        summary: row.summary,
        cover_image_url: media_url(row.cover_file_id),
        cover_alt_text: row.cover_alt_text,
        category: row.category,
        author_name,
        published_at,
        is_pinned: row.pinned_at.is_some(),
        tags,
    }
}

pub(crate) fn to_detail_dto(
    row: PostRecord,
    author_name: String,
    tags: Vec<PostTagRefDto>,
    fallback_published_at: DateTime<Utc>,
) -> PostDetailDto {
    let meta_title = non_blank_or(row.meta_title, row.title.clone());
    let meta_description = non_blank_or(row.meta_description, row.summary.clone());
    PostDetailDto {
        id: row.id,
        post_type: row.post_type,
        title: row.title,
        slug: row.slug,
        summary: row.summary,
        body: row.body,
        cover_image_url: media_url(row.cover_file_id),
        cover_alt_text: row.cover_alt_text,
        category: row.category,
        author_name,
        published_at: row.published_at.unwrap_or(fallback_published_at),
        updated_at: row.updated_at,
        expires_at: row.expires_at,
        attachment_url: media_url(row.attachment_file_id),
        meta_title,
        meta_description,
        tags,
    }
}

pub(crate) fn to_admin_summary_dto(row: PostRecord, author_name: String) -> PostAdminSummaryDto {
    PostAdminSummaryDto {
        id: row.id,
        post_type: row.post_type,
        title: row.title,
        slug: row.slug,
        status: row.status,
        category: row.category,
        author_name,
        published_at: row.published_at,
        pinned_at: row.pinned_at,
        version: row.version,
        updated_at: row.updated_at,
        deleted_at: row.deleted_at,
    }
}

pub(crate) fn to_admin_detail_dto(
    row: PostRecord,
    author_name: String,
    tags: Vec<PostTagRefDto>,
) -> PostAdminDetailDto {
    let cover_image_url = media_url(row.cover_file_id);
    PostAdminDetailDto {
        id: row.id,
        post_type: row.post_type,
        title: row.title,
        slug: row.slug,
        summary: row.summary,
        body: row.body,
        cover_file_id: row.cover_file_id,
        cover_alt_text: row.cover_alt_text,
        cover_image_url,
        category: row.category,
        status: row.status,
        published_at: row.published_at,
        scheduled_at: row.scheduled_at,
        expires_at: row.expires_at,
        attachment_file_id: row.attachment_file_id,
        pinned_at: row.pinned_at,
        meta_title: row.meta_title,
        meta_description: row.meta_description,
        tags,
        author_id: row.author_id,
        author_name,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
        deleted_at: row.deleted_at,
    }
}
