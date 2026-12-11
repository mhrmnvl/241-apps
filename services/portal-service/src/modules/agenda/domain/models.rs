use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::visibility::{ContentStatus, PUBLIC_MEDIA_PATH};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum AgendaScope {
    #[default]
    Upcoming,
    Past,
}

impl AgendaScope {
    pub fn as_str(self) -> &'static str {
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
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub location: String,
    pub cover_image_url: Option<String>,
    pub published_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AgendaAdminDto {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub description: String,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub location: String,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaMetaRecord {
    pub title: String,
    pub description: String,
    pub cover_file_id: Option<Uuid>,
    pub published_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub(crate) struct AgendaRecord {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub description: String,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub location: String,
    pub cover_file_id: Option<Uuid>,
    pub status: ContentStatus,
    pub published_at: Option<DateTime<Utc>>,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub author_id: Uuid,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub(crate) fn media_url(file_id: Option<Uuid>) -> Option<String> {
    file_id.map(|id| format!("{PUBLIC_MEDIA_PATH}/{id}"))
}

pub(crate) fn to_summary_dto(
    row: AgendaRecord,
    fallback_published_at: DateTime<Utc>,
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
    }
}
