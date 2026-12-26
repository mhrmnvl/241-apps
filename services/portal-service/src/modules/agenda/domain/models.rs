use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::visibility::{ContentStatus, PUBLIC_MEDIA_PATH};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum AgendaScope {
    #[default]
    Upcoming,
    Past,
}

impl AgendaScope {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Upcoming => "upcoming",
            Self::Past => "past",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AgendaSummaryDto {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub description: String,
    pub start_time: Timestamp,
    pub end_time: Timestamp,
    pub location: String,
    pub cover_image_url: Option<String>,
    pub published_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AgendaAdminDto {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub description: String,
    pub start_time: Timestamp,
    pub end_time: Timestamp,
    pub location: String,
    pub cover_file_id: Option<Uuid>,
    pub cover_image_url: Option<String>,
    pub status: ContentStatus,
    pub published_at: Option<Timestamp>,
    pub scheduled_at: Option<Timestamp>,
    pub author_id: Uuid,
    pub version: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaMetaRecord {
    pub title: String,
    pub description: String,
    pub cover_file_id: Option<Uuid>,
    pub published_at: Timestamp,
}

#[derive(Debug, Clone)]
pub(crate) struct AgendaRecord {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub description: String,
    pub start_time: Timestamp,
    pub end_time: Timestamp,
    pub location: String,
    pub cover_file_id: Option<Uuid>,
    pub status: ContentStatus,
    pub published_at: Option<Timestamp>,
    pub scheduled_at: Option<Timestamp>,
    pub author_id: Uuid,
    pub version: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

pub(crate) fn media_url(file_id: Option<Uuid>) -> Option<String> {
    file_id.map(|id| format!("{PUBLIC_MEDIA_PATH}/{id}"))
}

pub(crate) fn to_summary_dto(
    row: AgendaRecord,
    fallback_published_at: Timestamp,
) -> AgendaSummaryDto {
    AgendaSummaryDto {
        id: row.id,
        title: row.title,
        slug: row.slug,
        description: row.description,
        start_time: row.start_time,
        end_time: row.end_time,
        location: row.location,
        cover_image_url: media_url(row.cover_file_id),
        published_at: row.published_at.unwrap_or(fallback_published_at),
    }
}

pub(crate) fn to_admin_dto(row: AgendaRecord) -> AgendaAdminDto {
    AgendaAdminDto {
        id: row.id,
        title: row.title,
        slug: row.slug,
        description: row.description,
        start_time: row.start_time,
        end_time: row.end_time,
        location: row.location,
        cover_file_id: row.cover_file_id,
        cover_image_url: media_url(row.cover_file_id),
        status: row.status,
        published_at: row.published_at,
        scheduled_at: row.scheduled_at,
        author_id: row.author_id,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
        deleted_at: row.deleted_at,
    }
}
