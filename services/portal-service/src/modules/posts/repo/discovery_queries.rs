use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::domain::{PostMetaRecord, PostRecord};
use super::{
    PostDbRow, SELECT_POST_JOIN_CATEGORY, VISIBLE_WHERE, map_post_records, parse_post_type,
};
use crate::shared::visibility::PostType;

#[derive(FromRow)]
struct SitemapRow {
    post_type: String,
    slug: String,
    updated_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
struct MetaDbRow {
    title: String,
    summary: String,
    cover_file_id: Option<Uuid>,
    meta_title: Option<String>,
    meta_description: Option<String>,
    published_at: jiff_sqlx::Timestamp,
}

pub(crate) async fn find_latest_public_posts(
    pool: &PgPool,
    post_type: PostType,
    limit: i64,
    now: Timestamp,
) -> Result<Vec<PostRecord>, AppError> {
    let sql = format!(
        "{SELECT_POST_JOIN_CATEGORY}
         WHERE {VISIBLE_WHERE}
           AND p.type = $2
           AND (p.type <> 'PENGUMUMAN' OR p.expires_at IS NULL OR p.expires_at > $1)
         ORDER BY p.pinned_at DESC NULLS LAST, p.published_at DESC, p.id ASC
         LIMIT $3"
    );
    let rows: Vec<PostDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(post_type.as_str())
        .bind(limit)
        .fetch_all(pool)
        .await?;
    map_post_records(rows)
}

pub(crate) async fn search_public_posts(
    pool: &PgPool,
    pattern: &str,
    limit: i64,
    now: Timestamp,
) -> Result<Vec<PostRecord>, AppError> {
    let sql = format!(
        "{SELECT_POST_JOIN_CATEGORY}
         WHERE {VISIBLE_WHERE}
           AND (p.title ILIKE $2 ESCAPE '\\' OR p.summary ILIKE $2 ESCAPE '\\')
         ORDER BY p.pinned_at DESC NULLS LAST, p.published_at DESC, p.id ASC
         LIMIT $3"
    );
    let rows: Vec<PostDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(pattern)
        .bind(limit)
        .fetch_all(pool)
        .await?;
    map_post_records(rows)
}

pub(crate) async fn find_visible_for_sitemap(
    pool: &PgPool,
    now: Timestamp,
) -> Result<Vec<(PostType, String, Timestamp)>, AppError> {
    let sql = format!(
        "SELECT p.type AS post_type, p.slug, p.updated_at
         FROM portal_posts p
         WHERE {VISIBLE_WHERE}
         ORDER BY p.published_at DESC, p.id ASC"
    );
    let rows: Vec<SitemapRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .fetch_all(pool)
        .await?;
    rows.into_iter()
        .map(|row| {
            Ok((
                parse_post_type(&row.post_type)?,
                row.slug,
                row.updated_at.to_jiff(),
            ))
        })
        .collect()
}

pub(crate) async fn find_public_meta(
    pool: &PgPool,
    post_type: PostType,
    slug: &str,
    now: Timestamp,
) -> Result<Option<PostMetaRecord>, AppError> {
    let sql = format!(
        "SELECT p.title, p.summary, p.cover_file_id, p.meta_title, p.meta_description, p.published_at
         FROM portal_posts p
         WHERE {VISIBLE_WHERE} AND p.type = $2 AND p.slug = $3"
    );
    let row: Option<MetaDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(post_type.as_str())
        .bind(slug)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(|r| PostMetaRecord {
        title: r
            .meta_title
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or(r.title),
        description: r
            .meta_description
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or(r.summary),
        cover_file_id: r.cover_file_id,
        published_at: r.published_at.to_jiff(),
    }))
}
