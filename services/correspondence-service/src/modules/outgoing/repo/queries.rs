use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::outgoing::domain::{
    ListOutgoingLettersFilter, OutgoingLetter, OutgoingLetterStatus,
};
use crate::modules::outgoing::repo::{OUTGOING_COLS, map_outgoing_letter};

fn ilike_pattern(raw: &str) -> String {
    let escaped = raw
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

async fn count_filtered(
    pool: &PgPool,
    filter: &ListOutgoingLettersFilter,
    status_str: Option<&str>,
    search_pattern: Option<&str>,
) -> Result<i64, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM outgoing_letters
         WHERE deleted_at IS NULL
           AND ($1::int IS NULL OR letter_year = $1)
           AND ($2::uuid IS NULL OR category_id = $2)
           AND ($3::varchar IS NULL OR status = $3)
           AND (
               $4::text IS NULL
               OR letter_number ILIKE $4 ESCAPE '\\'
               OR subject ILIKE $4 ESCAPE '\\'
               OR recipient_summary ILIKE $4 ESCAPE '\\'
           )",
    )
    .bind(filter.year)
    .bind(filter.category_id)
    .bind(status_str)
    .bind(search_pattern)
    .fetch_one(pool)
    .await?)
}

pub(in crate::modules::outgoing) async fn list_paginated(
    pool: &PgPool,
    filter: &ListOutgoingLettersFilter,
) -> Result<(Vec<OutgoingLetter>, i64), AppError> {
    let search_pattern = filter.search.as_deref().map(ilike_pattern);
    let status_str = filter.status.map(OutgoingLetterStatus::as_db);
    let total = count_filtered(pool, filter, status_str, search_pattern.as_deref()).await?;
    let sort_col = filter.sort_by.as_sql();
    let sort_dir = filter.sort_order.as_sql();
    let sql = format!(
        "SELECT {OUTGOING_COLS}
         FROM outgoing_letters
         WHERE deleted_at IS NULL
           AND ($1::int IS NULL OR letter_year = $1)
           AND ($2::uuid IS NULL OR category_id = $2)
           AND ($3::varchar IS NULL OR status = $3)
           AND (
               $4::text IS NULL
               OR letter_number ILIKE $4 ESCAPE '\\'
               OR subject ILIKE $4 ESCAPE '\\'
               OR recipient_summary ILIKE $4 ESCAPE '\\'
           )
         ORDER BY {sort_col} {sort_dir}, id ASC
         LIMIT $5 OFFSET $6"
    );
    let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(filter.year)
        .bind(filter.category_id)
        .bind(status_str)
        .bind(&search_pattern)
        .bind(filter.limit)
        .bind(filter.offset)
        .fetch_all(pool)
        .await?;
    let items = rows
        .iter()
        .map(map_outgoing_letter)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((items, total))
}

pub(in crate::modules::outgoing) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<OutgoingLetter>, AppError> {
    let sql = format!(
        "SELECT {OUTGOING_COLS} FROM outgoing_letters WHERE id = $1 AND deleted_at IS NULL"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.as_ref().map(map_outgoing_letter).transpose()
}

pub(in crate::modules::outgoing) async fn lock_by_id_for_update(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<OutgoingLetter>, AppError> {
    let sql = format!(
        "SELECT {OUTGOING_COLS} FROM outgoing_letters WHERE id = $1 AND deleted_at IS NULL FOR UPDATE"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    row.as_ref().map(map_outgoing_letter).transpose()
}
