use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::{Executor, FromRow, PgPool, Postgres};
use uuid::Uuid;

use super::domain::FileRow;

#[derive(FromRow)]
struct FileDbRow {
    id: Uuid,
    category_id: Option<Uuid>,
    uploaded_by: Option<Uuid>,
    filename: String,
    original_name: String,
    mime_type: String,
    size_bytes: i32,
    storage_key: String,
    created_at: DateTime<Utc>,
}

impl From<FileDbRow> for FileRow {
    fn from(row: FileDbRow) -> Self {
        Self {
            id: row.id,
            category_id: row.category_id,
            uploaded_by: row.uploaded_by,
            filename: row.filename,
            original_name: row.original_name,
            mime_type: row.mime_type,
            size_bytes: row.size_bytes,
            storage_key: row.storage_key,
            created_at: row.created_at,
        }
    }
}

pub(crate) struct InsertFileParams<'a> {
    pub id: Uuid,
    pub category_id: Option<Uuid>,
    pub uploaded_by: Option<Uuid>,
    pub filename: &'a str,
    pub original_name: &'a str,
    pub mime_type: &'a str,
    pub size_bytes: i32,
    pub storage_key: &'a str,
}

pub(crate) async fn find_category_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<(Uuid, String)>, AppError> {
    let row: Option<(Uuid, String)> =
        sqlx::query_as("SELECT id, name FROM file_categories WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    Ok(row)
}

pub(crate) async fn insert_file(
    pool: &PgPool,
    params: InsertFileParams<'_>,
) -> Result<FileRow, AppError> {
    let row: FileDbRow = sqlx::query_as(
        "INSERT INTO files
         (id, category_id, uploaded_by, filename, original_name, mime_type, size_bytes, storage_key)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING id, category_id, uploaded_by, filename, original_name, mime_type, size_bytes, storage_key, created_at",
    )
    .bind(params.id)
    .bind(params.category_id)
    .bind(params.uploaded_by)
    .bind(params.filename)
    .bind(params.original_name)
    .bind(params.mime_type)
    .bind(params.size_bytes)
    .bind(params.storage_key)
    .fetch_one(pool)
    .await?;
    Ok(row.into())
}

pub(crate) async fn list_active_files(pool: &PgPool) -> Result<Vec<FileRow>, AppError> {
    let rows: Vec<FileDbRow> = sqlx::query_as(
        "SELECT id, category_id, uploaded_by, filename, original_name, mime_type, size_bytes, storage_key, created_at
         FROM files
         WHERE deleted_at IS NULL
         ORDER BY created_at DESC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub(crate) async fn find_active_file_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<FileRow>, AppError> {
    let row: Option<FileDbRow> = sqlx::query_as(
        "SELECT id, category_id, uploaded_by, filename, original_name, mime_type, size_bytes, storage_key, created_at
         FROM files
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub(crate) async fn soft_delete_file(
    pool: &PgPool,
    id: Uuid,
    now: DateTime<Utc>,
) -> Result<bool, AppError> {
    let result =
        sqlx::query("UPDATE files SET deleted_at = $2 WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .bind(now)
            .execute(pool)
            .await?;
    Ok(result.rows_affected() > 0)
}

pub(crate) async fn find_active_file_mimes<'e, E>(
    executor: E,
    ids: &[Uuid],
) -> Result<Vec<(Uuid, String)>, AppError>
where
    E: Executor<'e, Database = Postgres>,
{
    let rows: Vec<(Uuid, String)> =
        sqlx::query_as("SELECT id, mime_type FROM files WHERE id = ANY($1) AND deleted_at IS NULL")
            .bind(ids)
            .fetch_all(executor)
            .await?;
    Ok(rows)
}

pub(crate) async fn active_file_exists(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM files WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}
