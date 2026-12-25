use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use sqlx::{FromRow, PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{
    ALLOC_COLS, AllocationDbRow, ListPaymentsFilter, PaymentJoinRow, SELECT_PAYMENT_JOIN_SQL,
};
use crate::modules::payments::domain::{
    ActiveDepositRef, PayerPaymentSummary, PaymentAllocationRow, PaymentRow,
};
use crate::modules::payments::dto::PaymentSortBy;
use crate::shared::enums::{CashierDepositStatus, PaymentStatus};

const WHERE_CLAUSE: &str = "\
    ($1::uuid IS NULL OR sp.payer_user_id = $1) \
    AND ($2::date IS NULL OR sp.payment_date >= $2) \
    AND ($3::date IS NULL OR sp.payment_date <= $3) \
    AND ($4::uuid IS NULL OR sp.cash_account_id = $4) \
    AND ($5::text IS NULL OR sp.status = $5) \
    AND ($6::uuid[] IS NULL OR sp.payer_user_id = ANY($6)) \
    AND ($7::text IS NULL OR sp.receipt_number ILIKE $7 ESCAPE '\\' \
         OR COALESCE(sp.note, '') ILIKE $7 ESCAPE '\\' \
         OR EXISTS ( \
            SELECT 1 FROM student_bills sb WHERE sb.payer_user_id = sp.payer_user_id \
              AND (sb.payer_name_snapshot ILIKE $7 ESCAPE '\\' \
                   OR sb.payer_code_snapshot ILIKE $7 ESCAPE '\\') \
         ))";

#[derive(FromRow)]
struct PayerSummaryDbRow {
    total_posted: i64,
    posted_count: i64,
    voided_count: i64,
}

fn order_by_sql(sort_by: PaymentSortBy, sort_order: SortOrder) -> &'static str {
    match (sort_by, sort_order) {
        (PaymentSortBy::PaymentDate, SortOrder::Asc) => "sp.payment_date ASC, sp.id ASC",
        (PaymentSortBy::PaymentDate, SortOrder::Desc) => "sp.payment_date DESC, sp.id ASC",
        (PaymentSortBy::ReceiptNumber, SortOrder::Asc) => "sp.receipt_number ASC, sp.id ASC",
        (PaymentSortBy::ReceiptNumber, SortOrder::Desc) => "sp.receipt_number DESC, sp.id ASC",
        (PaymentSortBy::TotalAmount, SortOrder::Asc) => "sp.total_amount ASC, sp.id ASC",
        (PaymentSortBy::TotalAmount, SortOrder::Desc) => "sp.total_amount DESC, sp.id ASC",
        (PaymentSortBy::CreatedAt, SortOrder::Asc) => "sp.created_at ASC, sp.id ASC",
        (PaymentSortBy::CreatedAt, SortOrder::Desc) => "sp.created_at DESC, sp.id ASC",
    }
}

pub(in crate::modules::payments) async fn find_paginated(
    pool: &PgPool,
    filter: &ListPaymentsFilter,
) -> Result<(Vec<PaymentRow>, i64), AppError> {
    let status = filter.status.map(PaymentStatus::as_str);
    let count_sql = format!("SELECT COUNT(*) FROM student_payments sp WHERE {WHERE_CLAUSE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(filter.payer_user_id)
        .bind((filter.from_date).map(jiff_sqlx::Date::from))
        .bind((filter.to_date).map(jiff_sqlx::Date::from))
        .bind(filter.cash_account_id)
        .bind(status)
        .bind(filter.grade_payer_ids.as_deref())
        .bind(filter.search_pattern.as_deref())
        .fetch_one(pool)
        .await?;
    if total == 0 {
        return Ok((Vec::new(), 0));
    }

    let order_clause = order_by_sql(filter.sort_by, filter.sort_order);
    let list_sql = format!(
        "{SELECT_PAYMENT_JOIN_SQL} WHERE {WHERE_CLAUSE} ORDER BY {order_clause} LIMIT $8 OFFSET $9"
    );
    let mut conn = pool.acquire().await?;
    let rows: Vec<PaymentJoinRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind(filter.payer_user_id)
        .bind((filter.from_date).map(jiff_sqlx::Date::from))
        .bind((filter.to_date).map(jiff_sqlx::Date::from))
        .bind(filter.cash_account_id)
        .bind(status)
        .bind(filter.grade_payer_ids.as_deref())
        .bind(filter.search_pattern.as_deref())
        .bind(filter.limit)
        .bind(filter.offset)
        .fetch_all(&mut *conn)
        .await?;
    let assembled = attach_allocations_on_conn(&mut conn, rows).await?;
    Ok((assembled, total))
}

pub(in crate::modules::payments) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<PaymentRow>, AppError> {
    let mut conn = pool.acquire().await?;
    find_by_id_on_conn(&mut conn, id).await
}

pub(in crate::modules::payments) async fn find_by_id_on_conn(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<PaymentRow>, AppError> {
    let sql = format!("{SELECT_PAYMENT_JOIN_SQL} WHERE sp.id = $1");
    let row: Option<PaymentJoinRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let Some(payment) = row else {
        return Ok(None);
    };
    let mut list = attach_allocations_on_conn(conn, vec![payment]).await?;
    Ok(list.pop())
}

pub(in crate::modules::payments) async fn find_by_id_for_update_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<PaymentRow>, AppError> {
    let locked: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM student_payments WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;
    if locked.is_none() {
        return Ok(None);
    }
    find_by_id_on_conn(&mut *tx, id).await
}

pub(in crate::modules::payments) async fn find_active_deposit_for_payment_tx(
    tx: &mut Transaction<'_, Postgres>,
    payment_id: Uuid,
) -> Result<Option<ActiveDepositRef>, AppError> {
    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT cd.deposit_number, cd.status \
         FROM cashier_deposit_items cdi \
         JOIN cashier_deposits cd ON cd.id = cdi.deposit_id \
         WHERE cdi.payment_id = $1 AND cdi.is_active = true \
         LIMIT 1",
    )
    .bind(payment_id)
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

pub async fn get_payer_payment_summary(
    pool: &PgPool,
    payer_user_id: Uuid,
) -> Result<PayerPaymentSummary, AppError> {
    let row: PayerSummaryDbRow = sqlx::query_as(
        "SELECT \
            COALESCE(SUM(CASE WHEN status = 'POSTED' THEN total_amount ELSE 0 END), 0)::BIGINT \
                AS total_posted, \
            COUNT(*) FILTER (WHERE status = 'POSTED')::BIGINT AS posted_count, \
            COUNT(*) FILTER (WHERE status = 'VOIDED')::BIGINT AS voided_count \
         FROM student_payments \
         WHERE payer_user_id = $1",
    )
    .bind(payer_user_id)
    .fetch_one(pool)
    .await?;
    Ok(PayerPaymentSummary {
        total_posted_amount: row.total_posted,
        posted_count: row.posted_count,
        voided_count: row.voided_count,
    })
}

pub async fn list_payments_for_payer(
    pool: &PgPool,
    payer_user_id: Uuid,
) -> Result<Vec<PaymentRow>, AppError> {
    let sql = format!(
        "{SELECT_PAYMENT_JOIN_SQL} WHERE sp.payer_user_id = $1 \
         ORDER BY sp.payment_date ASC, sp.created_at ASC, sp.id ASC"
    );
    let mut conn = pool.acquire().await?;
    let rows: Vec<PaymentJoinRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(payer_user_id)
        .fetch_all(&mut *conn)
        .await?;
    attach_allocations_on_conn(&mut conn, rows).await
}

async fn attach_allocations_on_conn(
    conn: &mut PgConnection,
    payments: Vec<PaymentJoinRow>,
) -> Result<Vec<PaymentRow>, AppError> {
    if payments.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<Uuid> = payments.iter().map(|p| p.id).collect();
    let sql = format!(
        "SELECT {ALLOC_COLS} FROM student_payment_allocations \
         WHERE payment_id = ANY($1) ORDER BY created_at ASC, id ASC"
    );
    let raw: Vec<AllocationDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await?;
    let mut map: HashMap<Uuid, Vec<PaymentAllocationRow>> = HashMap::new();
    for alloc in raw.into_iter().map(PaymentAllocationRow::from) {
        map.entry(alloc.payment_id).or_default().push(alloc);
    }
    payments
        .into_iter()
        .map(|p| {
            let allocs = map.remove(&p.id).unwrap_or_default();
            p.into_payment_row(allocs)
        })
        .collect()
}
