use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use sqlx::{PgExecutor, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{ACCOUNT_COLS, ListSavingsAccountsFilter, SavingsAccountDbRow};
use crate::modules::savings::domain::SavingsAccountRow;
use crate::modules::savings::dto::SavingsAccountSortBy;

const ACCOUNT_WHERE: &str = "\
    ($1::uuid[] IS NULL OR user_id = ANY($1)) \
    AND ($2::bool IS NULL OR is_active = $2)";

fn account_order_sql(sort_by: SavingsAccountSortBy, sort_order: SortOrder) -> &'static str {
    match (sort_by, sort_order) {
        (SavingsAccountSortBy::CurrentBalance, SortOrder::Asc) => "current_balance ASC, id ASC",
        (SavingsAccountSortBy::CurrentBalance, SortOrder::Desc) => "current_balance DESC, id ASC",
        (SavingsAccountSortBy::UpdatedAt, SortOrder::Asc) => "updated_at ASC, id ASC",
        (SavingsAccountSortBy::UpdatedAt, SortOrder::Desc) => "updated_at DESC, id ASC",
        (SavingsAccountSortBy::CreatedAt, SortOrder::Asc) => "created_at ASC, id ASC",
        (SavingsAccountSortBy::CreatedAt, SortOrder::Desc) => "created_at DESC, id ASC",
    }
}

pub(in crate::modules::savings) async fn find_paginated_accounts(
    pool: &PgPool,
    filter: &ListSavingsAccountsFilter,
) -> Result<(Vec<SavingsAccountRow>, i64, i64), AppError> {
    let count_sql = format!("SELECT COUNT(*) FROM student_savings_accounts WHERE {ACCOUNT_WHERE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(filter.user_ids.as_deref())
        .bind(filter.is_active)
        .fetch_one(pool)
        .await?;
    let total_liability = sum_total_liability(pool).await?;
    if total == 0 {
        return Ok((Vec::new(), 0, total_liability));
    }
    let order = account_order_sql(filter.sort_by, filter.sort_order);
    let sql = format!(
        "SELECT {ACCOUNT_COLS} FROM student_savings_accounts WHERE {ACCOUNT_WHERE} \
         ORDER BY {order} LIMIT $3 OFFSET $4"
    );
    let rows: Vec<SavingsAccountDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(filter.user_ids.as_deref())
        .bind(filter.is_active)
        .bind(filter.limit)
        .bind(filter.offset)
        .fetch_all(pool)
        .await?;
    Ok((
        rows.into_iter().map(SavingsAccountRow::from).collect(),
        total,
        total_liability,
    ))
}

pub async fn sum_total_liability(pool: &PgPool) -> Result<i64, AppError> {
    let sum: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(current_balance), 0)::BIGINT FROM student_savings_accounts",
    )
    .fetch_one(pool)
    .await?;
    Ok(sum)
}

pub async fn find_account_by_user_id<'e, E>(
    executor: E,
    user_id: Uuid,
) -> Result<Option<SavingsAccountRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!("SELECT {ACCOUNT_COLS} FROM student_savings_accounts WHERE user_id = $1");
    let row: Option<SavingsAccountDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .fetch_optional(executor)
        .await?;
    Ok(row.map(SavingsAccountRow::from))
}

pub(in crate::modules::savings) async fn find_account_by_user_id_for_update_tx(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
) -> Result<Option<SavingsAccountRow>, AppError> {
    let sql = format!(
        "SELECT {ACCOUNT_COLS} FROM student_savings_accounts WHERE user_id = $1 FOR UPDATE"
    );
    let row: Option<SavingsAccountDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .fetch_optional(&mut **tx)
        .await?;
    Ok(row.map(SavingsAccountRow::from))
}
