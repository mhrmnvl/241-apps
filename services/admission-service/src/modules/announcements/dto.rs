use chrono::{DateTime, Utc};
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::domain::{AnnouncementRow, AnnouncementWaveInfo};
use crate::shared::http_utils::{deserialize_optional_bool, deserialize_optional_uuid};

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListAnnouncementsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub search: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_uuid")]
    #[param(value_type = Option<Uuid>)]
    pub wave_id: Option<Uuid>,
    #[serde(default, deserialize_with = "deserialize_optional_bool")]
    #[param(value_type = Option<bool>)]
    pub is_published: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AnnouncementWaveDto {
    pub id: Uuid,
    pub name: String,
    pub code: String,
}

impl From<AnnouncementWaveInfo> for AnnouncementWaveDto {
    fn from(wave: AnnouncementWaveInfo) -> Self {
        Self {
            id: wave.id,
            name: wave.name,
            code: wave.code,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AnnouncementDto {
    pub id: Uuid,
    pub title: String,
    pub content: String,
    pub published_at: Option<DateTime<Utc>>,
    pub wave_id: Option<Uuid>,
    pub wave: Option<AnnouncementWaveDto>,
    pub is_published: bool,
    pub created_by_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<AnnouncementRow> for AnnouncementDto {
    fn from(row: AnnouncementRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            content: row.content,
            published_at: row.published_at,
            wave_id: row.wave_id,
            wave: row.wave.map(AnnouncementWaveDto::from),
            is_published: row.is_published,
            created_by_id: row.created_by_id,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateAnnouncementRequest {
    pub title: String,
    pub content: String,
    #[serde(default)]
    pub wave_id: Option<Uuid>,
    #[serde(default)]
    pub is_published: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateAnnouncementRequest {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub wave_id: PatchField<Uuid>,
    #[serde(default)]
    pub is_published: Option<bool>,
}
