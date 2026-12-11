use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::domain::{AgendaMetaRecord, AgendaRecord, AgendaScope};
use super::{AgendaDbRow, SELECT_AGENDA_COLUMNS, VISIBLE_WHERE, map_records};
use crate::shared::slug::{DEFAULT_PLAIN_SUMMARY_LIMIT, to_plain_summary};

#[derive(FromRow)]
struct SitemapAgendaRow {
    slug: String,
    updated_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct MetaAgendaRow {
    title: String,
    description: String,
    cover_file_id: Option<Uuid>,
    published_at: DateTime<Utc>,
}

pub(crate) async fn find_public_agendas(
    pool: &PgPool,
    scope: AgendaScope,
    now: DateTime<Utc>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<AgendaRecord>, i64), AppError> {
    let scope_filter = match scope {
        AgendaScope::Upcoming => "a.end_time >= $1",
        AgendaScope::Past => "a.end_time < $1",
    };
    let order_by = match scope {
        AgendaScope::Upcoming => "a.start_time ASC, a.id ASC",
        AgendaScope::Past => "a.start_time DESC, a.id ASC",
    };
    let count_sql = format!(
        "SELECT COUNT(*)
         FROM portal_agenda_entries a
         WHERE {VISIBLE_WHERE} AND {scope_filter}"
    );
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(now)
        .fetch_one(pool)
        .await?;

    let list_sql = format!(
        "SELECT {SELECT_AGENDA_COLUMNS}
         FROM portal_agenda_entries a
         WHERE {VISIBLE_WHERE} AND {scope_filter}
         ORDER BY {order_by}
         LIMIT $2 OFFSET $3"
    );
    let rows: Vec<AgendaDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind(now)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    Ok((map_records(rows)?, total))
}

pub(crate) async fn find_public_agenda_by_slug(
    pool: &PgPool,
    slug: &str,
    now: DateTime<Utc>,
) -> Result<Option<AgendaRecord>, AppError> {
    let sql = format!(
        "SELECT {SELECT_AGENDA_COLUMNS}
         FROM portal_agenda_entries a
         WHERE {VISIBLE_WHERE} AND a.slug = $2"
    );
    let row: Option<AgendaDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(now)
        .bind(slug)
        .fetch_optional(pool)
        .await?;
    row.map(AgendaDbRow::into_record).transpose()
}

pub(crate) async fn find_upcoming(
    pool: &PgPool,
    limit: i64,
    now: DateTime<Utc>,
) -> Result<Vec<AgendaRecord>, AppError> {
    let sql = format!(
        "SELECT {SELECT_AGENDA_COLUMNS}
         FROM portal_agenda_entries a
         WHERE {VISIBLE_WHERE} AND a.end_time >= $1
         ORDER BY a.start_time ASC, a.id ASC
         LIMIT $2"
    );
    let rows: Vec<AgendaDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(now)
        .bind(limit)
        .fetch_all(pool)
        .await?;
    map_records(rows)
}

pub(crate) async fn search_public(
    pool: &PgPool,
    pattern: &str,
    limit: i64,
    now: DateTime<Utc>,
) -> Result<Vec<AgendaRecord>, AppError> {
    let sql = format!(
        "SELECT {SELECT_AGENDA_COLUMNS}
         FROM portal_agenda_entries a
         WHERE {VISIBLE_WHERE}
           AND (a.title ILIKE $2 ESCAPE '\\' OR a.location ILIKE $2 ESCAPE '\\')
         ORDER BY a.start_time DESC, a.id ASC
         LIMIT $3"
    );
    let rows: Vec<AgendaDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(now)
        .bind(pattern)
        .bind(limit)
        .fetch_all(pool)
        .await?;
    map_records(rows)
}

pub(crate) async fn find_visible_for_sitemap(
    pool: &PgPool,
    now: DateTime<Utc>,
) -> Result<Vec<(String, DateTime<Utc>)>, AppError> {
    let sql = format!(
        "SELECT a.slug, a.updated_at
         FROM portal_agenda_entries a
         WHERE {VISIBLE_WHERE}
         ORDER BY a.start_time DESC, a.id ASC"
    );
    let rows: Vec<SitemapAgendaRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(now)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(|r| (r.slug, r.updated_at)).collect())
}

pub(crate) async fn find_public_meta(
    pool: &PgPool,
    slug: &str,
    now: DateTime<Utc>,
) -> Result<Option<AgendaMetaRecord>, AppError> {
    let sql = format!(
        "SELECT a.title, a.description, a.cover_file_id, a.published_at
         FROM portal_agenda_entries a
         WHERE {VISIBLE_WHERE} AND a.slug = $2"
    );
    let row: Option<MetaAgendaRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(now)
        .bind(slug)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(|r| {
        let fallback = r.title.clone();
        let plain = to_plain_summary(Some(&r.description), DEFAULT_PLAIN_SUMMARY_LIMIT);
        AgendaMetaRecord {
            title: r.title,
            description: if plain.is_empty() { fallback } else { plain },
            cover_file_id: r.cover_file_id,
            published_at: r.published_at,
        }
    }))
}
