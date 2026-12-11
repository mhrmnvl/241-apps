use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::AgendaRecord;
use super::{AgendaDbRow, SELECT_AGENDA_COLUMNS, map_records};
use crate::shared::visibility::ContentStatus;

pub(crate) struct AdminAgendaFilter<'a> {
    pub status: Option<ContentStatus>,
    pub search_pattern: Option<&'a str>,
    pub include_deleted: bool,
}

pub(crate) async fn find_admin_agendas(
    pool: &PgPool,
    filter: &AdminAgendaFilter<'_>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<AgendaRecord>, i64), AppError> {
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM portal_agenda_entries a
         WHERE ($1::boolean OR a.deleted_at IS NULL)
           AND ($2::varchar IS NULL OR a.status = $2)
           AND ($3::text IS NULL OR a.title ILIKE $3 ESCAPE '\\' OR a.location ILIKE $3 ESCAPE '\\')",
    )
    .bind(filter.include_deleted)
    .bind(filter.status.map(ContentStatus::as_str))
    .bind(filter.search_pattern)
    .fetch_one(pool)
    .await?;

    let sql = format!(
        "SELECT {SELECT_AGENDA_COLUMNS}
         FROM portal_agenda_entries a
         WHERE ($1::boolean OR a.deleted_at IS NULL)
           AND ($2::varchar IS NULL OR a.status = $2)
           AND ($3::text IS NULL OR a.title ILIKE $3 ESCAPE '\\' OR a.location ILIKE $3 ESCAPE '\\')
         ORDER BY a.start_time DESC, a.id ASC
         LIMIT $4 OFFSET $5"
    );
    let rows: Vec<AgendaDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(filter.include_deleted)
        .bind(filter.status.map(ContentStatus::as_str))
        .bind(filter.search_pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    Ok((map_records(rows)?, total))
}

pub(crate) async fn find_active_agenda_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<AgendaRecord>, AppError> {
    let sql = format!(
        "SELECT {SELECT_AGENDA_COLUMNS}
         FROM portal_agenda_entries a
         WHERE a.id = $1 AND a.deleted_at IS NULL"
    );
    let row: Option<AgendaDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.map(AgendaDbRow::into_record).transpose()
}

pub(crate) async fn lock_active_agenda_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<AgendaRecord>, AppError> {
    let sql = format!(
        "SELECT {SELECT_AGENDA_COLUMNS}
         FROM portal_agenda_entries a
         WHERE a.id = $1 AND a.deleted_at IS NULL
         FOR UPDATE"
    );
    let row: Option<AgendaDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    row.map(AgendaDbRow::into_record).transpose()
}
