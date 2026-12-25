use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::domain::FileRow;

#[derive(FromRow)]
struct FileDbRow {
    id: Uuid,
    category_id: Option<Uuid>,
    uploaded_by_id: Option<Uuid>,
    filename: String,
    original_name: String,
    mime_type: String,
    size_bytes: i32,
    storage_key: String,
    created_at: jiff_sqlx::Timestamp,
}

impl From<FileDbRow> for FileRow {
    fn from(row: FileDbRow) -> Self {
        Self {
            id: row.id,
            category_id: row.category_id,
            uploaded_by_id: row.uploaded_by_id,
            filename: row.filename,
            original_name: row.original_name,
            mime_type: row.mime_type,
            size_bytes: row.size_bytes,
            storage_key: row.storage_key,
            created_at: row.created_at.to_jiff(),
        }
    }
}

pub(crate) struct InsertFileParams<'a> {
    pub id: Uuid,
    pub category_id: Option<Uuid>,
    pub uploaded_by_id: Option<Uuid>,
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
         (id, category_id, uploaded_by_id, filename, original_name, mime_type, size_bytes, storage_key)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING id, category_id, uploaded_by_id, filename, original_name, mime_type, size_bytes, storage_key, created_at",
    )
    .bind(params.id)
    .bind(params.category_id)
    .bind(params.uploaded_by_id)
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
        "SELECT id, category_id, uploaded_by_id, filename, original_name, mime_type, size_bytes, storage_key, created_at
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
        "SELECT id, category_id, uploaded_by_id, filename, original_name, mime_type, size_bytes, storage_key, created_at
         FROM files
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub(crate) async fn lock_active_file_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<FileRow>, AppError> {
    let row: Option<FileDbRow> = sqlx::query_as(
        "SELECT id, category_id, uploaded_by_id, filename, original_name, mime_type, size_bytes, storage_key, created_at
         FROM files
         WHERE id = $1 AND deleted_at IS NULL
         FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(row.map(Into::into))
}

pub(crate) async fn soft_delete_file_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    now: Timestamp,
) -> Result<bool, AppError> {
    let result =
        sqlx::query("UPDATE files SET deleted_at = $2 WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .bind(jiff_sqlx::Timestamp::from(now))
            .execute(&mut **tx)
            .await?;
    Ok(result.rows_affected() > 0)
}

pub(crate) async fn lock_active_file_mimes_tx(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[Uuid],
) -> Result<Vec<(Uuid, String)>, AppError> {
    let rows: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, mime_type
         FROM files
         WHERE id = ANY($1) AND deleted_at IS NULL
         ORDER BY id ASC
         FOR SHARE",
    )
    .bind(ids)
    .fetch_all(&mut **tx)
    .await?;
    Ok(rows)
}

pub(crate) async fn lock_active_file_share_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<bool, AppError> {
    let found: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM files WHERE id = $1 AND deleted_at IS NULL FOR SHARE")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;
    Ok(found.is_some())
}

pub(crate) async fn lock_active_file_ids_share_tx(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[Uuid],
) -> Result<Vec<Uuid>, AppError> {
    let found: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id
         FROM files
         WHERE id = ANY($1) AND deleted_at IS NULL
         ORDER BY id ASC
         FOR SHARE",
    )
    .bind(ids)
    .fetch_all(&mut **tx)
    .await?;
    Ok(found)
}
