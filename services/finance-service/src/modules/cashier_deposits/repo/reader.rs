use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::item_mapper::map_item_row;
use super::{
    DEPOSIT_COLS, DepositDbRow, DepositItemJoinRow, ListDepositsFilter, SELECT_DEPOSIT_ITEMS_SQL,
};
use crate::modules::cashier_deposits::domain::{CashierDepositItemRow, CashierDepositRow};
use crate::shared::enums::CashierDepositStatus;

const WHERE_CLAUSE: &str = "\
    ($1::text IS NULL OR status = $1) \
    AND ($2::uuid IS NULL OR submitted_by_id = $2) \
    AND ($3::date IS NULL OR deposit_date >= $3) \
    AND ($4::date IS NULL OR deposit_date <= $4) \
    AND ($5::text IS NULL OR deposit_number ILIKE $5 ESCAPE '\\' \
         OR COALESCE(note, '') ILIKE $5 ESCAPE '\\')";

pub(in crate::modules::cashier_deposits) async fn find_paginated(
    pool: &PgPool,
    filter: &ListDepositsFilter,
) -> Result<(Vec<CashierDepositRow>, i64), AppError> {
    let status = filter.status.map(CashierDepositStatus::as_str);
    let count_sql = format!("SELECT COUNT(*) FROM cashier_deposits WHERE {WHERE_CLAUSE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(status)
        .bind(filter.submitted_by_id)
        .bind((filter.from_date).map(jiff_sqlx::Date::from))
        .bind((filter.to_date).map(jiff_sqlx::Date::from))
        .bind(filter.search_pattern.as_deref())
        .fetch_one(pool)
        .await?;
    if total == 0 {
        return Ok((Vec::new(), 0));
    }

    let list_sql = format!(
        "SELECT {DEPOSIT_COLS} FROM cashier_deposits WHERE {WHERE_CLAUSE} \
         ORDER BY deposit_date DESC, created_at DESC, id ASC LIMIT $6 OFFSET $7"
    );
    let mut conn = pool.acquire().await?;
    let rows: Vec<DepositDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind(status)
        .bind(filter.submitted_by_id)
        .bind((filter.from_date).map(jiff_sqlx::Date::from))
        .bind((filter.to_date).map(jiff_sqlx::Date::from))
        .bind(filter.search_pattern.as_deref())
        .bind(filter.limit)
        .bind(filter.offset)
        .fetch_all(&mut *conn)
        .await?;
    let assembled = attach_items_on_conn(&mut conn, rows).await?;
    Ok((assembled, total))
}

pub(in crate::modules::cashier_deposits) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<CashierDepositRow>, AppError> {
    let mut conn = pool.acquire().await?;
    find_by_id_on_conn(&mut conn, id).await
}

pub(in crate::modules::cashier_deposits) async fn find_by_id_on_conn(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<CashierDepositRow>, AppError> {
    let sql = format!("SELECT {DEPOSIT_COLS} FROM cashier_deposits WHERE id = $1");
    let row: Option<DepositDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let mut list = attach_items_on_conn(conn, vec![row]).await?;
    Ok(list.pop())
}

pub(in crate::modules::cashier_deposits) async fn find_by_id_for_update_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<CashierDepositRow>, AppError> {
    let locked: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM cashier_deposits WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;
    if locked.is_none() {
        return Ok(None);
    }
    find_by_id_on_conn(&mut *tx, id).await
}

async fn attach_items_on_conn(
    conn: &mut PgConnection,
    rows: Vec<DepositDbRow>,
) -> Result<Vec<CashierDepositRow>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let raw_items: Vec<DepositItemJoinRow> = sqlx::query_as(SELECT_DEPOSIT_ITEMS_SQL)
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await?;

    let mut map: HashMap<Uuid, Vec<CashierDepositItemRow>> = HashMap::new();
    for raw in raw_items {
        let item = map_item_row(raw)?;
        map.entry(item.deposit_id).or_default().push(item);
    }

    rows.into_iter()
        .map(|row| {
            let items = map.remove(&row.id).unwrap_or_default();
            row.into_row(items)
        })
        .collect()
}
