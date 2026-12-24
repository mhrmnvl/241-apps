use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{
    ACCOUNT_COLS, ListSavingsTransactionsFilter, SavingsAccountDbRow, SavingsTransactionDbRow,
    TX_COLS,
};
use crate::modules::savings::domain::{
    ActiveSavingsDepositRef, SavingsAccountRow, SavingsTransactionRow,
};
use crate::modules::savings::dto::SavingsTxSortBy;
use crate::shared::enums::{CashierDepositStatus, SavingsTxStatus, SavingsTxType};

const TX_WHERE: &str = "\
    savings_account_id = $1 \
    AND ($2::text IS NULL OR type = $2) \
    AND ($3::text IS NULL OR status = $3) \
    AND ($4::date IS NULL OR transaction_date >= $4) \
    AND ($5::date IS NULL OR transaction_date <= $5)";

fn tx_order_sql(sort_by: SavingsTxSortBy, sort_order: SortOrder) -> &'static str {
    match (sort_by, sort_order) {
        (SavingsTxSortBy::TransactionDate, SortOrder::Asc) => {
            "transaction_date ASC, created_at ASC, id ASC"
        }
        (SavingsTxSortBy::TransactionDate, SortOrder::Desc) => {
            "transaction_date DESC, created_at DESC, id ASC"
        }
        (SavingsTxSortBy::SlipNumber, SortOrder::Asc) => "slip_number ASC, id ASC",
        (SavingsTxSortBy::SlipNumber, SortOrder::Desc) => "slip_number DESC, id ASC",
        (SavingsTxSortBy::Amount, SortOrder::Asc) => "amount ASC, id ASC",
        (SavingsTxSortBy::Amount, SortOrder::Desc) => "amount DESC, id ASC",
        (SavingsTxSortBy::CreatedAt, SortOrder::Asc) => "created_at ASC, id ASC",
        (SavingsTxSortBy::CreatedAt, SortOrder::Desc) => "created_at DESC, id ASC",
    }
}

pub(in crate::modules::savings) async fn find_account_and_tx_for_update_tx(
    tx: &mut Transaction<'_, Postgres>,
    tx_id: Uuid,
) -> Result<Option<(SavingsAccountRow, SavingsTransactionRow)>, AppError> {
    let account_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT savings_account_id FROM student_savings_transactions WHERE id = $1",
    )
    .bind(tx_id)
    .fetch_optional(&mut **tx)
    .await?;
    let Some(account_id) = account_id else {
        return Ok(None);
    };
    let acc_sql =
        format!("SELECT {ACCOUNT_COLS} FROM student_savings_accounts WHERE id = $1 FOR UPDATE");
    let acc_row: Option<SavingsAccountDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(acc_sql))
        .bind(account_id)
        .fetch_optional(&mut **tx)
        .await?;
    let Some(account) = acc_row.map(SavingsAccountRow::from) else {
        return Ok(None);
    };
    let tx_sql =
        format!("SELECT {TX_COLS} FROM student_savings_transactions WHERE id = $1 FOR UPDATE");
    let tx_row: Option<SavingsTransactionDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(tx_sql))
        .bind(tx_id)
        .fetch_optional(&mut **tx)
        .await?;
    let Some(tx_row) = tx_row else {
        return Ok(None);
    };
    Ok(Some((account, SavingsTransactionRow::try_from(tx_row)?)))
}

pub(in crate::modules::savings) async fn find_paginated_transactions(
    pool: &PgPool,
    filter: &ListSavingsTransactionsFilter,
) -> Result<(Vec<SavingsTransactionRow>, i64), AppError> {
    let tx_type = filter.tx_type.map(SavingsTxType::as_str);
    let status = filter.status.map(SavingsTxStatus::as_str);
    let count_sql = format!("SELECT COUNT(*) FROM student_savings_transactions WHERE {TX_WHERE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(filter.savings_account_id)
        .bind(tx_type)
        .bind(status)
        .bind((filter.date_from).map(jiff_sqlx::Date::from))
        .bind((filter.date_to).map(jiff_sqlx::Date::from))
        .fetch_one(pool)
        .await?;
    if total == 0 {
        return Ok((Vec::new(), 0));
    }
    let order = tx_order_sql(filter.sort_by, filter.sort_order);
    let sql = format!(
        "SELECT {TX_COLS} FROM student_savings_transactions WHERE {TX_WHERE} \
         ORDER BY {order} LIMIT $6 OFFSET $7"
    );
    let rows: Vec<SavingsTransactionDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(filter.savings_account_id)
        .bind(tx_type)
        .bind(status)
        .bind((filter.date_from).map(jiff_sqlx::Date::from))
        .bind((filter.date_to).map(jiff_sqlx::Date::from))
        .bind(filter.limit)
        .bind(filter.offset)
        .fetch_all(pool)
        .await?;
    let mapped = rows
        .into_iter()
        .map(SavingsTransactionRow::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((mapped, total))
}

pub(in crate::modules::savings) async fn find_active_deposit_for_savings_tx(
    tx: &mut Transaction<'_, Postgres>,
    savings_tx_id: Uuid,
) -> Result<Option<ActiveSavingsDepositRef>, AppError> {
    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT cd.deposit_number, cd.status \
         FROM cashier_deposit_items cdi \
         JOIN cashier_deposits cd ON cd.id = cdi.deposit_id \
         WHERE cdi.savings_transaction_id = $1 AND cdi.is_active = true \
         LIMIT 1",
    )
    .bind(savings_tx_id)
    .fetch_optional(&mut **tx)
    .await?;
    row.map(|(deposit_number, raw_status)| {
        let status: CashierDepositStatus = raw_status
            .parse()
            .map_err(|err| AppError::internal(format!("invalid deposit status: {err}")))?;
        Ok(ActiveSavingsDepositRef {
            deposit_number,
            status,
        })
    })
    .transpose()
}
