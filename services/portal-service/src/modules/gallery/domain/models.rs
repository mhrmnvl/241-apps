use chrono::{DateTime, NaiveDate, Utc};
use platform_core::response::PaginationMeta;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::visibility::{ContentStatus, PUBLIC_MEDIA_PATH};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AlbumSummaryDto {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub event_date: NaiveDate,
    pub cover_image_url: Option<String>,
    pub photo_count: i64,
    pub published_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GalleryPhotoDto {
    pub id: Uuid,
    pub image_url: String,
    pub caption: Option<String>,
    pub alt_text: String,
    pub display_order: i32,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PublicGalleryPhotosDto {
    pub data: Vec<GalleryPhotoDto>,
    pub meta: PaginationMeta,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PublicGalleryAlbumDetailDto {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub event_date: NaiveDate,
    pub cover_image_url: Option<String>,
    pub photo_count: i64,
    pub published_at: DateTime<Utc>,
    pub photos: PublicGalleryPhotosDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GalleryAlbumDto {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub event_date: NaiveDate,
    pub cover_file_id: Option<Uuid>,
    pub cover_image_url: Option<String>,
    pub status: ContentStatus,
    pub published_at: Option<DateTime<Utc>>,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub author_id: Uuid,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GalleryAlbumListItemDto {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub event_date: NaiveDate,
    pub cover_file_id: Option<Uuid>,
    pub status: ContentStatus,
    pub published_at: Option<DateTime<Utc>>,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub author_id: Uuid,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub photo_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GalleryPhotoAdminDto {
    pub id: Uuid,
    pub album_id: Uuid,
    pub file_id: Uuid,
    pub image_url: String,
    pub caption: Option<String>,
    pub alt_text: String,
    pub display_order: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GalleryAlbumDetailDto {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub event_date: NaiveDate,
    pub cover_file_id: Option<Uuid>,
    pub cover_image_url: Option<String>,
    pub status: ContentStatus,
    pub published_at: Option<DateTime<Utc>>,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub author_id: Uuid,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub photos: Vec<GalleryPhotoAdminDto>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlbumMetaRecord {
    pub title: String,
    pub description: String,
    pub cover_file_id: Option<Uuid>,
    pub published_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub(crate) struct AlbumRecord {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub event_date: NaiveDate,
    pub cover_file_id: Option<Uuid>,
    pub status: ContentStatus,
    pub published_at: Option<DateTime<Utc>>,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub author_id: Uuid,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub(crate) struct PhotoRecord {
    pub id: Uuid,
    pub album_id: Uuid,
    pub file_id: Uuid,
    pub caption: Option<String>,
    pub alt_text: String,
    pub display_order: i32,
    pub created_at: DateTime<Utc>,
}

pub(crate) fn media_url(file_id: Option<Uuid>) -> Option<String> {
    file_id.map(|id| format!("{PUBLIC_MEDIA_PATH}/{id}"))
}

pub(crate) fn to_album_dto(row: AlbumRecord) -> GalleryAlbumDto {
    GalleryAlbumDto {
        id: row.id,
        title: row.title,
        slug: row.slug,
        description: row.description,
        event_date: row.event_date,
        cover_file_id: row.cover_file_id,
        cover_image_url: media_url(row.cover_file_id),
        status: row.status,
        published_at: row.published_at,
        scheduled_at: row.scheduled_at,
        author_id: row.author_id,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

pub(crate) fn to_photo_admin_dto(row: PhotoRecord) -> GalleryPhotoAdminDto {
    GalleryPhotoAdminDto {
        id: row.id,
        album_id: row.album_id,
        file_id: row.file_id,
        image_url: format!("{PUBLIC_MEDIA_PATH}/{}", row.file_id),
        caption: row.caption,
        alt_text: row.alt_text,
        display_order: row.display_order,
        created_at: row.created_at,
    }
}
