use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::incoming::domain::{
    IncomingDispositionStatusFilter, IncomingLetter, IncomingLetterUrgency,
    ListIncomingLettersFilter,
};
use crate::modules::incoming::repo::{INCOMING_COLS, list_by_incoming_ids, map_incoming_letter};

const FILTER_WHERE: &str = "deleted_at IS NULL
   AND ($1::int IS NULL OR agenda_year = $1)
   AND ($2::varchar IS NULL OR urgency = $2)
   AND (
       $3::varchar IS NULL
       OR ($3 = 'NONE' AND NOT EXISTS (
           SELECT 1 FROM letter_dispositions d
           WHERE d.incoming_letter_id = incoming_letters.id
             AND d.deleted_at IS NULL
       ))
       OR ($3 <> 'NONE' AND EXISTS (
           SELECT 1 FROM letter_dispositions d
           WHERE d.incoming_letter_id = incoming_letters.id
             AND d.deleted_at IS NULL
             AND d.status = $3
       ))
   )
   AND (
       $4::text IS NULL
       OR origin_letter_number ILIKE $4 ESCAPE '\\'
       OR sender_name ILIKE $4 ESCAPE '\\'
       OR subject ILIKE $4 ESCAPE '\\'
       OR ($5::int IS NOT NULL AND agenda_number = $5)
   )";

fn ilike_pattern(raw: &str) -> String {
    let escaped = raw
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

async fn count_filtered(
    pool: &PgPool,
    filter: &ListIncomingLettersFilter,
    urgency_str: Option<&str>,
    disp_filter_str: Option<&str>,
    search_pattern: Option<&str>,
) -> Result<i64, AppError> {
    let sql = format!("SELECT COUNT(*) FROM incoming_letters WHERE {FILTER_WHERE}");
    Ok(sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(filter.year)
        .bind(urgency_str)
        .bind(disp_filter_str)
        .bind(search_pattern)
        .bind(filter.search_agenda_number)
        .fetch_one(pool)
        .await?)
}

pub(in crate::modules::incoming) async fn list_paginated(
    pool: &PgPool,
    filter: &ListIncomingLettersFilter,
) -> Result<(Vec<IncomingLetter>, i64), AppError> {
    let search_pattern = filter.search.as_deref().map(ilike_pattern);
    let urgency_str = filter.urgency.map(IncomingLetterUrgency::as_db);
    let disp_filter_str = filter
        .disposition_status
        .map(IncomingDispositionStatusFilter::as_db);
    let total = count_filtered(
        pool,
        filter,
        urgency_str,
        disp_filter_str,
        search_pattern.as_deref(),
    )
    .await?;
    let sort_col = filter.sort_by.as_sql();
    let sort_dir = filter.sort_order.as_sql();
    let sql = format!(
        "SELECT {INCOMING_COLS}
         FROM incoming_letters
         WHERE {FILTER_WHERE}
         ORDER BY {sort_col} {sort_dir}, id ASC
         LIMIT $6 OFFSET $7"
    );
    let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(filter.year)
        .bind(urgency_str)
        .bind(disp_filter_str)
        .bind(&search_pattern)
        .bind(filter.search_agenda_number)
        .bind(filter.limit)
        .bind(filter.offset)
        .fetch_all(pool)
        .await?;
    let mut items = rows
        .iter()
        .map(map_incoming_letter)
        .collect::<Result<Vec<_>, _>>()?;
    if !items.is_empty() {
        let ids: Vec<Uuid> = items.iter().map(|item| item.id).collect();
        let mut by_letter = list_by_incoming_ids(pool, &ids).await?;
        for item in &mut items {
            item.dispositions = by_letter.remove(&item.id).unwrap_or_default();
        }
    }
    Ok((items, total))
}

pub(in crate::modules::incoming) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<IncomingLetter>, AppError> {
    let sql = format!(
        "SELECT {INCOMING_COLS} FROM incoming_letters WHERE id = $1 AND deleted_at IS NULL"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    let Some(mut letter) = row.as_ref().map(map_incoming_letter).transpose()? else {
        return Ok(None);
    };
    let mut by_letter = list_by_incoming_ids(pool, &[id]).await?;
    letter.dispositions = by_letter.remove(&id).unwrap_or_default();
    Ok(Some(letter))
}

pub(in crate::modules::incoming) async fn exists_active(
    pool: &PgPool,
    id: Uuid,
) -> Result<bool, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM incoming_letters WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?)
}

pub(in crate::modules::incoming) async fn lock_by_id_for_update(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<IncomingLetter>, AppError> {
    let sql = format!(
        "SELECT {INCOMING_COLS} FROM incoming_letters WHERE id = $1 AND deleted_at IS NULL FOR UPDATE"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    row.as_ref().map(map_incoming_letter).transpose()
}

pub(in crate::modules::incoming) async fn lock_by_id_for_share(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<bool, AppError> {
    let found: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM incoming_letters WHERE id = $1 AND deleted_at IS NULL FOR SHARE",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(found.is_some())
}
