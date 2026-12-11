use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::domain::{PageMetaRecord, PageRecord, PublicNavRecord, non_blank_or};
use super::{PageDbRow, SELECT_PAGE_COLUMNS, VISIBLE_WHERE, map_page_records};
use crate::shared::slug::{DEFAULT_PLAIN_SUMMARY_LIMIT, to_plain_summary};

#[derive(FromRow)]
struct PublicNavDbRow {
    id: Uuid,
    label: String,
    page_slug: Option<String>,
    route_key: Option<String>,
    external_url: Option<String>,
}

#[derive(FromRow)]
struct SitemapPageRow {
    slug: String,
    updated_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
struct MetaPageRow {
    title: String,
    body: String,
    meta_title: Option<String>,
    meta_description: Option<String>,
    published_at: jiff_sqlx::Timestamp,
}

pub(crate) async fn find_public_page_by_slug(
    pool: &PgPool,
    slug: &str,
    now: Timestamp,
) -> Result<Option<PageRecord>, AppError> {
    let sql = format!(
        "SELECT {SELECT_PAGE_COLUMNS}
         FROM portal_pages p
         WHERE {VISIBLE_WHERE} AND p.slug = $2"
    );
    let row: Option<PageDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(slug)
        .fetch_optional(pool)
        .await?;
    row.map(PageDbRow::into_record).transpose()
}

pub(crate) async fn search_public_pages(
    pool: &PgPool,
    pattern: &str,
    limit: i64,
    now: Timestamp,
) -> Result<Vec<PageRecord>, AppError> {
    let sql = format!(
        "SELECT {SELECT_PAGE_COLUMNS}
         FROM portal_pages p
         WHERE {VISIBLE_WHERE}
           AND (p.title ILIKE $2 ESCAPE '\\' OR p.meta_description ILIKE $2 ESCAPE '\\')
         ORDER BY p.updated_at DESC, p.id ASC
         LIMIT $3"
    );
    let rows: Vec<PageDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(pattern)
        .bind(limit)
        .fetch_all(pool)
        .await?;
    map_page_records(rows)
}

pub(crate) async fn find_visible_for_sitemap(
    pool: &PgPool,
    now: Timestamp,
) -> Result<Vec<(String, Timestamp)>, AppError> {
    let sql = format!(
        "SELECT p.slug, p.updated_at
         FROM portal_pages p
         WHERE {VISIBLE_WHERE}
         ORDER BY p.updated_at DESC, p.id ASC"
    );
    let rows: Vec<SitemapPageRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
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
) -> Result<Option<PageMetaRecord>, AppError> {
    let sql = format!(
        "SELECT p.title, p.body, p.meta_title, p.meta_description, p.published_at
         FROM portal_pages p
         WHERE {VISIBLE_WHERE} AND p.slug = $2"
    );
    let row: Option<MetaPageRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(slug)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(|r| {
        let title = non_blank_or(r.meta_title, r.title);
        let plain = to_plain_summary(Some(&r.body), DEFAULT_PLAIN_SUMMARY_LIMIT);
        let description = non_blank_or(r.meta_description, plain);
        PageMetaRecord {
            title,
            description,
            published_at: r.published_at.to_jiff(),
        }
    }))
}

pub(crate) async fn list_public_nav_items(
    pool: &PgPool,
    now: Timestamp,
) -> Result<Vec<PublicNavRecord>, AppError> {
    let sql = format!(
        "SELECT n.id, n.label, p.slug AS page_slug, n.route_key, n.external_url
         FROM portal_nav_items n
         LEFT JOIN portal_pages p ON p.id = n.page_id
         WHERE n.is_active = TRUE
           AND (n.page_id IS NULL OR ({VISIBLE_WHERE}))
         ORDER BY n.display_order ASC, n.id ASC"
    );
    let rows: Vec<PublicNavDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .fetch_all(pool)
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| PublicNavRecord {
            id: row.id,
            label: row.label,
            page_slug: row.page_slug,
            route_key: row.route_key,
            external_url: row.external_url,
        })
        .collect())
}
