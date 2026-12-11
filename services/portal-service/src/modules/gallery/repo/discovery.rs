use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::domain::{AlbumMetaRecord, AlbumSummaryDto};
use super::VISIBLE_WHERE;
use super::public::{PublicAlbumDbRow, SELECT_PUBLIC_ALBUM};
use crate::shared::slug::{DEFAULT_PLAIN_SUMMARY_LIMIT, to_plain_summary};

#[derive(FromRow)]
struct SitemapAlbumRow {
    slug: String,
    updated_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
struct MetaAlbumRow {
    title: String,
    description: Option<String>,
    cover_file_id: Option<Uuid>,
    published_at: jiff_sqlx::Timestamp,
}

pub(crate) async fn find_latest_public_albums(
    pool: &PgPool,
    limit: i64,
    now: Timestamp,
) -> Result<Vec<AlbumSummaryDto>, AppError> {
    let sql = format!(
        "SELECT {SELECT_PUBLIC_ALBUM}
         FROM portal_gallery_albums a
         WHERE {VISIBLE_WHERE}
         ORDER BY a.event_date DESC, a.id ASC
         LIMIT $2"
    );
    let rows: Vec<PublicAlbumDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(limit)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(PublicAlbumDbRow::into_dto).collect())
}

pub(crate) async fn search_public_albums(
    pool: &PgPool,
    pattern: &str,
    limit: i64,
    now: Timestamp,
) -> Result<Vec<AlbumSummaryDto>, AppError> {
    let sql = format!(
        "SELECT {SELECT_PUBLIC_ALBUM}
         FROM portal_gallery_albums a
         WHERE {VISIBLE_WHERE}
           AND (a.title ILIKE $2 ESCAPE '\\' OR a.description ILIKE $2 ESCAPE '\\')
         ORDER BY a.event_date DESC, a.id ASC
         LIMIT $3"
    );
    let rows: Vec<PublicAlbumDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(pattern)
        .bind(limit)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(PublicAlbumDbRow::into_dto).collect())
}

pub(crate) async fn find_visible_for_sitemap(
    pool: &PgPool,
    now: Timestamp,
) -> Result<Vec<(String, Timestamp)>, AppError> {
    let sql = format!(
        "SELECT a.slug, a.updated_at
         FROM portal_gallery_albums a
         WHERE {VISIBLE_WHERE}
         ORDER BY a.event_date DESC, a.id ASC"
    );
    let rows: Vec<SitemapAlbumRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .fetch_all(pool)
        .await?;
    Ok(rows
        .into_iter()
        .map(|r| (r.slug, r.updated_at.to_jiff()))
        .collect())
}

pub(crate) async fn find_public_meta(
    pool: &PgPool,
    slug: &str,
    now: Timestamp,
) -> Result<Option<AlbumMetaRecord>, AppError> {
    let sql = format!(
        "SELECT a.title, a.description, a.cover_file_id, a.published_at
         FROM portal_gallery_albums a
         WHERE {VISIBLE_WHERE} AND a.slug = $2"
    );
    let row: Option<MetaAlbumRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(slug)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(|r| {
        let fallback = r.title.clone();
        let plain = to_plain_summary(r.description.as_deref(), DEFAULT_PLAIN_SUMMARY_LIMIT);
        AlbumMetaRecord {
            title: r.title,
            description: if plain.is_empty() { fallback } else { plain },
            cover_file_id: r.cover_file_id,
            published_at: r.published_at.to_jiff(),
        }
    }))
}
