use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::PageRecord;
use super::{PageDbRow, SELECT_PAGE_COLUMNS, map_page_records};
use crate::shared::unique_slug::map_slug_conflict;

pub(crate) struct InsertPageParams<'a> {
    pub title: &'a str,
    pub slug: &'a str,
    pub body: &'a str,
    pub meta_title: Option<&'a str>,
    pub meta_description: Option<&'a str>,
    pub author_id: Uuid,
}

pub(crate) struct UpdatePageParams<'a> {
    pub id: Uuid,
    pub expected_version: i32,
    pub title: &'a str,
    pub slug: &'a str,
    pub body: &'a str,
    pub meta_title: Option<&'a str>,
    pub meta_description: Option<&'a str>,
    pub now: Timestamp,
}

pub(crate) async fn list_pages(
    pool: &PgPool,
    include_deleted: bool,
) -> Result<Vec<PageRecord>, AppError> {
    let sql = format!(
        "SELECT {SELECT_PAGE_COLUMNS}
         FROM portal_pages p
         WHERE ($1 OR p.deleted_at IS NULL)
         ORDER BY p.updated_at DESC, p.id ASC"
    );
    let rows: Vec<PageDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(include_deleted)
        .fetch_all(pool)
        .await?;
    map_page_records(rows)
}

pub(crate) async fn find_active_page_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<PageRecord>, AppError> {
    let sql = format!(
        "SELECT {SELECT_PAGE_COLUMNS}
         FROM portal_pages p
         WHERE p.id = $1 AND p.deleted_at IS NULL"
    );
    let row: Option<PageDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.map(PageDbRow::into_record).transpose()
}

pub(crate) async fn lock_active_page_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<PageRecord>, AppError> {
    let sql = format!(
        "SELECT {SELECT_PAGE_COLUMNS}
         FROM portal_pages p
         WHERE p.id = $1 AND p.deleted_at IS NULL
         FOR UPDATE OF p"
    );
    let row: Option<PageDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    row.map(PageDbRow::into_record).transpose()
}

pub(crate) async fn insert_page_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: InsertPageParams<'_>,
) -> Result<PageRecord, AppError> {
    let row: PageDbRow = sqlx::query_as(
        "INSERT INTO portal_pages (title, slug, body, meta_title, meta_description, author_id)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id, title, slug, body, meta_title, meta_description, status,
                   published_at, author_id, version, created_at, updated_at",
    )
    .bind(params.title)
    .bind(params.slug)
    .bind(params.body)
    .bind(params.meta_title)
    .bind(params.meta_description)
    .bind(params.author_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_slug_conflict)?;
    row.into_record()
}

pub(crate) async fn update_page_fields_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: UpdatePageParams<'_>,
) -> Result<Option<PageRecord>, AppError> {
    let row: Option<PageDbRow> = sqlx::query_as(
        "UPDATE portal_pages
         SET title = $3,
             slug = $4,
             body = $5,
             meta_title = $6,
             meta_description = $7,
             version = version + 1,
             updated_at = $8
         WHERE id = $1 AND version = $2 AND deleted_at IS NULL
         RETURNING id, title, slug, body, meta_title, meta_description, status,
                   published_at, author_id, version, created_at, updated_at",
    )
    .bind(params.id)
    .bind(params.expected_version)
    .bind(params.title)
    .bind(params.slug)
    .bind(params.body)
    .bind(params.meta_title)
    .bind(params.meta_description)
    .bind(jiff_sqlx::Timestamp::from(params.now))
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_slug_conflict)?;
    row.map(PageDbRow::into_record).transpose()
}

pub(crate) async fn publish_page_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    expected_version: i32,
    published_at: Timestamp,
    now: Timestamp,
) -> Result<Option<PageRecord>, AppError> {
    let row: Option<PageDbRow> = sqlx::query_as(
        "UPDATE portal_pages
         SET status = 'PUBLISHED',
             published_at = $3,
             version = version + 1,
             updated_at = $4
         WHERE id = $1 AND version = $2 AND deleted_at IS NULL
         RETURNING id, title, slug, body, meta_title, meta_description, status,
                   published_at, author_id, version, created_at, updated_at",
    )
    .bind(id)
    .bind(expected_version)
    .bind(jiff_sqlx::Timestamp::from(published_at))
    .bind(jiff_sqlx::Timestamp::from(now))
    .fetch_optional(&mut **tx)
    .await?;
    row.map(PageDbRow::into_record).transpose()
}

pub(crate) async fn unpublish_page_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    expected_version: i32,
    now: Timestamp,
) -> Result<Option<PageRecord>, AppError> {
    let row: Option<PageDbRow> = sqlx::query_as(
        "UPDATE portal_pages
         SET status = 'DRAFT',
             published_at = NULL,
             version = version + 1,
             updated_at = $3
         WHERE id = $1 AND version = $2 AND deleted_at IS NULL
         RETURNING id, title, slug, body, meta_title, meta_description, status,
                   published_at, author_id, version, created_at, updated_at",
    )
    .bind(id)
    .bind(expected_version)
    .bind(jiff_sqlx::Timestamp::from(now))
    .fetch_optional(&mut **tx)
    .await?;
    row.map(PageDbRow::into_record).transpose()
}

pub(crate) async fn soft_delete_page_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    now: Timestamp,
) -> Result<bool, AppError> {
    let res = sqlx::query(
        "UPDATE portal_pages
         SET deleted_at = $2, updated_at = $2
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(jiff_sqlx::Timestamp::from(now))
    .execute(&mut **tx)
    .await?;
    Ok(res.rows_affected() > 0)
}
