use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::domain::DownloadRow;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DownloadAdminDto {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub file_name: String,
    pub size_bytes: i32,
    pub sort_order: i32,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<DownloadRow> for DownloadAdminDto {
    fn from(row: DownloadRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            description: row.description,
            file_name: row.file_name,
            size_bytes: row.size_bytes,
            sort_order: row.sort_order,
            is_active: row.is_active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ActiveDownloadDto {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub file_name: String,
    pub size_bytes: i32,
}

impl From<DownloadRow> for ActiveDownloadDto {
    fn from(row: DownloadRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            description: row.description,
            file_name: row.file_name,
            size_bytes: row.size_bytes,
        }
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReorderDownloadsRequest {
    pub ids: Vec<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[expect(dead_code, reason = "multipart schema for OpenAPI generation")]
pub(crate) struct DownloadMultipartForm {
    pub title: Option<String>,
    pub description: Option<String>,
    pub is_active: Option<bool>,
    #[schema(value_type = Option<String>, format = Binary)]
    pub file: Option<Vec<u8>>,
}
