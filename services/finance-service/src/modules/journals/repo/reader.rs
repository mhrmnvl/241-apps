use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{EntryRow, JournalHeader, LineRow, ListJournalsFilter, build_dto};
use crate::modules::journals::dto::{JournalEntryDto, JournalLineDto, JournalSortBy};
use crate::shared::enums::{JournalSourceType, JournalStatus};

const ENTRY_COLS: &str = "je.id, je.entry_number, je.entry_date, je.description, je.source_type, \
    je.source_id, je.source_ref, je.status, je.reverses_entry_id, \
    je.reversed_by_entry_id, je.created_by_id, je.created_at";

const WHERE_CLAUSE: &str = "\
    ($1::date IS NULL OR je.entry_date >= $1) \
    AND ($2::date IS NULL OR je.entry_date <= $2) \
    AND ($3::text IS NULL OR je.source_type = $3) \
    AND ($4::text IS NULL OR je.status = $4) \
    AND (($5::uuid IS NULL AND $6::uuid IS NULL) OR EXISTS ( \
        SELECT 1 FROM journal_lines jl \
        WHERE jl.journal_entry_id = je.id \
          AND ($5::uuid IS NULL OR jl.fund_id = $5) \
          AND ($6::uuid IS NULL OR jl.account_id = $6) \
    )) \
    AND ($7::text IS NULL OR je.entry_number ILIKE $7 ESCAPE '\\' \
         OR je.description ILIKE $7 ESCAPE '\\' \
         OR COALESCE(je.source_ref, '') ILIKE $7 ESCAPE '\\')";

fn order_by_sql(sort_by: JournalSortBy, sort_order: SortOrder) -> &'static str {
    match (sort_by, sort_order) {
        (JournalSortBy::EntryDate, SortOrder::Asc) => "je.entry_date ASC, je.id ASC",
        (JournalSortBy::EntryDate, SortOrder::Desc) => "je.entry_date DESC, je.id ASC",
        (JournalSortBy::EntryNumber, SortOrder::Asc) => "je.entry_number ASC, je.id ASC",
        (JournalSortBy::EntryNumber, SortOrder::Desc) => "je.entry_number DESC, je.id ASC",
        (JournalSortBy::CreatedAt, SortOrder::Asc) => "je.created_at ASC, je.id ASC",
        (JournalSortBy::CreatedAt, SortOrder::Desc) => "je.created_at DESC, je.id ASC",
    }
}

pub(crate) async fn find_paginated(
    pool: &PgPool,
    filter: &ListJournalsFilter,
) -> Result<(Vec<JournalEntryDto>, i64), AppError> {
    let source_str = filter.source_type.map(JournalSourceType::as_str);
    let status_str = filter.status.map(JournalStatus::as_str);
    let count_sql = format!("SELECT COUNT(*) FROM journal_entries je WHERE {WHERE_CLAUSE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind((filter.from_date).map(jiff_sqlx::Date::from))
        .bind((filter.to_date).map(jiff_sqlx::Date::from))
        .bind(source_str)
        .bind(status_str)
        .bind(filter.fund_id)
        .bind(filter.account_id)
        .bind(filter.search_pattern.as_deref())
        .fetch_one(pool)
        .await?;
    if total == 0 {
        return Ok((Vec::new(), 0));
    }

    let order_clause = order_by_sql(filter.sort_by, filter.sort_order);
    let list_sql = format!(
        "SELECT {ENTRY_COLS} FROM journal_entries je WHERE {WHERE_CLAUSE} \
         ORDER BY {order_clause} LIMIT $8 OFFSET $9"
    );
    let entries: Vec<EntryRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind((filter.from_date).map(jiff_sqlx::Date::from))
        .bind((filter.to_date).map(jiff_sqlx::Date::from))
        .bind(source_str)
        .bind(status_str)
        .bind(filter.fund_id)
        .bind(filter.account_id)
        .bind(filter.search_pattern.as_deref())
        .bind(filter.limit)
        .bind(filter.offset)
        .fetch_all(pool)
        .await?;

    let entry_ids: Vec<Uuid> = entries.iter().map(|e| e.id).collect();
    let mut lines_by_entry = fetch_lines_grouped(pool, &entry_ids).await?;
    let items = entries
        .into_iter()
        .map(|entry| {
            let lines = lines_by_entry.remove(&entry.id).unwrap_or_default();
            build_dto(entry, lines)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((items, total))
}

pub(crate) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<JournalEntryDto>, AppError> {
    let sql = format!("SELECT {ENTRY_COLS} FROM journal_entries je WHERE je.id = $1");
    let Some(entry) = sqlx::query_as::<_, EntryRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?
    else {
        return Ok(None);
    };
    let mut lines_map = fetch_lines_grouped(pool, &[id]).await?;
    let lines = lines_map.remove(&id).unwrap_or_default();
    Ok(Some(build_dto(entry, lines)?))
}

pub(crate) async fn find_header_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<JournalHeader>, AppError> {
    let row: Option<(String, String, Option<Uuid>)> = sqlx::query_as(
        "SELECT entry_number, source_type, source_id FROM journal_entries WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    row.map(|(entry_number, source_type, source_id)| {
        let parsed: JournalSourceType = source_type
            .parse()
            .map_err(|err| AppError::internal(format!("invalid journal source_type: {err}")))?;
        Ok(JournalHeader {
            entry_number,
            source_type: parsed,
            source_id,
        })
    })
    .transpose()
}

async fn fetch_lines_grouped(
    pool: &PgPool,
    entry_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<JournalLineDto>>, AppError> {
    if entry_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<LineRow> = sqlx::query_as(
        "SELECT id, journal_entry_id, line_order, account_id, fund_id, category_id, debit, credit, memo \
         FROM journal_lines WHERE journal_entry_id = ANY($1) \
         ORDER BY journal_entry_id ASC, line_order ASC",
    )
    .bind(entry_ids)
    .fetch_all(pool)
    .await?;

    let mut grouped: HashMap<Uuid, Vec<JournalLineDto>> = HashMap::new();
    for l in rows {
        grouped
            .entry(l.journal_entry_id)
            .or_default()
            .push(JournalLineDto {
                id: l.id,
                line_order: l.line_order,
                account_id: l.account_id,
                fund_id: l.fund_id,
                category_id: l.category_id,
                debit: l.debit,
                credit: l.credit,
                memo: l.memo,
            });
    }
    Ok(grouped)
}
