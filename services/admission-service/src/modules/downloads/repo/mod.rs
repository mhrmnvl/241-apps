pub(super) mod reader;
pub(super) mod writer;

use sqlx::FromRow;
use uuid::Uuid;

use super::domain::DownloadRow;

pub(super) const SELECT_COLUMNS: &str = "\
    SELECT id, title, description, file_key, file_name, size_bytes, sort_order, is_active, created_at, updated_at \
    FROM admission_downloads";

#[derive(Debug, FromRow)]
pub(super) struct DownloadDbRow {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub file_key: String,
    pub file_name: String,
    pub size_bytes: i32,
    pub sort_order: i32,
    pub is_active: bool,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

impl From<DownloadDbRow> for DownloadRow {
    fn from(row: DownloadDbRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            description: row.description,
            file_key: row.file_key,
            file_name: row.file_name,
            size_bytes: row.size_bytes,
            sort_order: row.sort_order,
            is_active: row.is_active,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        }
    }
}
