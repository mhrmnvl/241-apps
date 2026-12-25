use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{AlbumRecord, GalleryAlbumListItemDto};
use super::{AlbumDbRow, AlbumListDbRow, SELECT_ALBUM_COLUMNS};
use crate::shared::unique_slug::map_slug_conflict;

pub(crate) struct UpdateAlbumParams<'a> {
    pub id: Uuid,
    pub expected_version: i32,
    pub title: &'a str,
    pub slug: &'a str,
    pub description: Option<&'a str>,
    pub event_date: Date,
    pub cover_file_id: Option<Uuid>,
    pub now: Timestamp,
}

pub(crate) async fn find_admin_albums(
    pool: &PgPool,
    search_pattern: Option<&str>,
    include_deleted: bool,
    limit: i64,
    offset: i64,
) -> Result<(Vec<GalleryAlbumListItemDto>, i64), AppError> {
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM portal_gallery_albums a
         WHERE ($1::boolean OR a.deleted_at IS NULL)
           AND ($2::text IS NULL OR a.title ILIKE $2 ESCAPE '\\' OR a.description ILIKE $2 ESCAPE '\\')",
    )
    .bind(include_deleted)
    .bind(search_pattern)
    .fetch_one(pool)
    .await?;

    let sql = format!(
        "SELECT {SELECT_ALBUM_COLUMNS},
                (SELECT COUNT(*) FROM portal_gallery_photos ph WHERE ph.album_id = a.id) AS photo_count
         FROM portal_gallery_albums a
         WHERE ($1::boolean OR a.deleted_at IS NULL)
           AND ($2::text IS NULL OR a.title ILIKE $2 ESCAPE '\\' OR a.description ILIKE $2 ESCAPE '\\')
         ORDER BY a.event_date DESC, a.id ASC
         LIMIT $3 OFFSET $4"
    );
    let rows: Vec<AlbumListDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(include_deleted)
        .bind(search_pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    let items = rows
        .into_iter()
        .map(AlbumListDbRow::into_dto)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((items, total))
}

pub(crate) async fn find_active_album_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<AlbumRecord>, AppError> {
    let sql = format!(
        "SELECT {SELECT_ALBUM_COLUMNS}
         FROM portal_gallery_albums a
         WHERE a.id = $1 AND a.deleted_at IS NULL"
    );
    let row: Option<AlbumDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.map(AlbumDbRow::into_record).transpose()
}

pub(crate) async fn lock_active_album_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<AlbumRecord>, AppError> {
    let sql = format!(
        "SELECT {SELECT_ALBUM_COLUMNS}
         FROM portal_gallery_albums a
         WHERE a.id = $1 AND a.deleted_at IS NULL
         FOR UPDATE"
    );
    let row: Option<AlbumDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    row.map(AlbumDbRow::into_record).transpose()
}

pub(crate) async fn insert_album_tx(
    tx: &mut Transaction<'_, Postgres>,
    title: &str,
    slug: &str,
    description: Option<&str>,
    event_date: Date,
    cover_file_id: Option<Uuid>,
    author_id: Uuid,
) -> Result<AlbumRecord, AppError> {
    let row: AlbumDbRow = sqlx::query_as(
        "INSERT INTO portal_gallery_albums (title, slug, description, event_date, cover_file_id, status, author_id)
         VALUES ($1, $2, $3, $4, $5, 'DRAFT', $6)
         RETURNING id, title, slug, description, event_date, cover_file_id, status, published_at, scheduled_at, author_id, version, created_at, updated_at",
    )
    .bind(title)
    .bind(slug)
    .bind(description)
    .bind(jiff_sqlx::Date::from(event_date))
    .bind(cover_file_id)
    .bind(author_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_slug_conflict)?;
    row.into_record()
}

pub(crate) async fn update_album_fields_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: UpdateAlbumParams<'_>,
) -> Result<Option<AlbumRecord>, AppError> {
    let row: Option<AlbumDbRow> = sqlx::query_as(
        "UPDATE portal_gallery_albums
         SET title = $3,
             slug = $4,
             description = $5,
             event_date = $6,
             cover_file_id = $7,
             version = version + 1,
             updated_at = $8
         WHERE id = $1 AND version = $2 AND deleted_at IS NULL
         RETURNING id, title, slug, description, event_date, cover_file_id, status, published_at, scheduled_at, author_id, version, created_at, updated_at",
    )
    .bind(params.id)
    .bind(params.expected_version)
    .bind(params.title)
    .bind(params.slug)
    .bind(params.description)
    .bind(jiff_sqlx::Date::from(params.event_date))
    .bind(params.cover_file_id)
    .bind(jiff_sqlx::Timestamp::from(params.now))
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_slug_conflict)?;
    row.map(AlbumDbRow::into_record).transpose()
}
