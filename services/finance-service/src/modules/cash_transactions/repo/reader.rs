use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use sqlx::{PgExecutor, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{CashTransactionJoinRow, ListCashTransactionsFilter, SELECT_JOIN_SQL};
use crate::modules::cash_transactions::domain::{ActiveDepositRef, CashTransactionRecord};
use crate::modules::cash_transactions::dto::CashTransactionSortBy;
use crate::shared::enums::{CashTransactionStatus, CashierDepositStatus, CategoryDirection};

const WHERE_CLAUSE: &str = "\
    ($1::date IS NULL OR ct.transaction_date >= $1) \
    AND ($2::date IS NULL OR ct.transaction_date <= $2) \
    AND ($3::text IS NULL OR ct.direction = $3) \
    AND ($4::text IS NULL OR ct.status = $4) \
    AND ($5::uuid IS NULL OR ct.cash_account_id = $5) \
    AND ($6::uuid IS NULL OR ct.fund_id = $6) \
    AND ($7::uuid IS NULL OR ct.category_id = $7) \
    AND ($8::text IS NULL OR ct.document_number ILIKE $8 ESCAPE '\\' \
         OR ct.description ILIKE $8 ESCAPE '\\' \
         OR COALESCE(ct.counterparty, '') ILIKE $8 ESCAPE '\\')";

fn order_by_sql(sort_by: CashTransactionSortBy, sort_order: SortOrder) -> &'static str {
    match (sort_by, sort_order) {
        (CashTransactionSortBy::TransactionDate, SortOrder::Asc) => {
            "ct.transaction_date ASC, ct.id ASC"
        }
        (CashTransactionSortBy::TransactionDate, SortOrder::Desc) => {
            "ct.transaction_date DESC, ct.id ASC"
        }
        (CashTransactionSortBy::DocumentNumber, SortOrder::Asc) => {
            "ct.document_number ASC, ct.id ASC"
        }
        (CashTransactionSortBy::DocumentNumber, SortOrder::Desc) => {
            "ct.document_number DESC, ct.id ASC"
        }
        (CashTransactionSortBy::Amount, SortOrder::Asc) => "ct.amount ASC, ct.id ASC",
        (CashTransactionSortBy::Amount, SortOrder::Desc) => "ct.amount DESC, ct.id ASC",
        (CashTransactionSortBy::CreatedAt, SortOrder::Asc) => "ct.created_at ASC, ct.id ASC",
        (CashTransactionSortBy::CreatedAt, SortOrder::Desc) => "ct.created_at DESC, ct.id ASC",
    }
}

pub(in crate::modules::cash_transactions) async fn find_paginated(
    pool: &PgPool,
    filter: &ListCashTransactionsFilter,
) -> Result<(Vec<CashTransactionRecord>, i64), AppError> {
    let dir_str = filter.direction.map(CategoryDirection::as_str);
    let status_str = filter.status.map(CashTransactionStatus::as_str);
    let count_sql = format!("SELECT COUNT(*) FROM cash_transactions ct WHERE {WHERE_CLAUSE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind((filter.from_date).map(jiff_sqlx::Date::from))
        .bind((filter.to_date).map(jiff_sqlx::Date::from))
        .bind(dir_str)
        .bind(status_str)
        .bind(filter.cash_account_id)
        .bind(filter.fund_id)
        .bind(filter.category_id)
        .bind(filter.search_pattern.as_deref())
        .fetch_one(pool)
        .await?;
    if total == 0 {
        return Ok((Vec::new(), 0));
    }

    let order_clause = order_by_sql(filter.sort_by, filter.sort_order);
    let list_sql = format!(
        "{SELECT_JOIN_SQL} WHERE {WHERE_CLAUSE} ORDER BY {order_clause} LIMIT $9 OFFSET $10"
    );
    let rows: Vec<CashTransactionJoinRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind((filter.from_date).map(jiff_sqlx::Date::from))
        .bind((filter.to_date).map(jiff_sqlx::Date::from))
        .bind(dir_str)
        .bind(status_str)
        .bind(filter.cash_account_id)
        .bind(filter.fund_id)
        .bind(filter.category_id)
        .bind(filter.search_pattern.as_deref())
        .bind(filter.limit)
        .bind(filter.offset)
        .fetch_all(pool)
        .await?;
    let records = rows
        .into_iter()
        .map(CashTransactionRecord::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((records, total))
}

pub(in crate::modules::cash_transactions) async fn find_by_id<'e, E>(
    executor: E,
    id: Uuid,
) -> Result<Option<CashTransactionRecord>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!("{SELECT_JOIN_SQL} WHERE ct.id = $1");
    let row: Option<CashTransactionJoinRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(executor)
        .await?;
    row.map(CashTransactionRecord::try_from).transpose()
}

pub(in crate::modules::cash_transactions) async fn find_by_id_for_update_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<CashTransactionRecord>, AppError> {
    let sql = format!("{SELECT_JOIN_SQL} WHERE ct.id = $1 FOR UPDATE OF ct");
    let row: Option<CashTransactionJoinRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    row.map(CashTransactionRecord::try_from).transpose()
}

pub(in crate::modules::cash_transactions) async fn find_active_deposit_for_cash_tx(
    tx: &mut Transaction<'_, Postgres>,
    cash_transaction_id: Uuid,
) -> Result<Option<ActiveDepositRef>, AppError> {
    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT cd.deposit_number, cd.status \
         FROM cashier_deposit_items cdi \
         JOIN cashier_deposits cd ON cd.id = cdi.deposit_id \
         WHERE cdi.cash_transaction_id = $1 AND cdi.is_active = true \
         LIMIT 1",
    )
    .bind(cash_transaction_id)
    .fetch_optional(&mut **tx)
    .await?;
    row.map(|(deposit_number, raw_status)| {
        let status: CashierDepositStatus = raw_status
            .parse()
            .map_err(|err| AppError::internal(format!("invalid deposit status: {err}")))?;
        Ok(ActiveDepositRef {
            deposit_number,
            status,
        })
    })
    .transpose()
}
