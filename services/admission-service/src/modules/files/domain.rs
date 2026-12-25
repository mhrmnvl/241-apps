use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRow {
    pub id: Uuid,
    pub category_id: Option<Uuid>,
    pub uploaded_by_id: Option<Uuid>,
    pub application_id: Option<Uuid>,
    pub filename: String,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub storage_key: String,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FileSummaryDto {
    pub id: Uuid,
    pub filename: String,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub storage_key: String,
}

impl From<FileRow> for FileSummaryDto {
    fn from(row: FileRow) -> Self {
        Self {
            id: row.id,
            filename: row.filename,
            original_name: row.original_name,
            mime_type: row.mime_type,
            size_bytes: row.size_bytes,
            storage_key: row.storage_key,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct SaveFileRecordInput {
    pub uploaded_by_id: Option<Uuid>,
    pub application_id: Option<Uuid>,
    pub filename: String,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub storage_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ServableFile {
    pub id: Uuid,
    pub original_name: String,
    pub mime_type: String,
    pub storage_key: String,
}
