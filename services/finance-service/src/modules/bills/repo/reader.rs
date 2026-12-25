use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::ListBillsFilter;
use super::rows::{ADJ_COLS, BILL_COLS, BillAdjustmentDbRow, BillDbRow, BillItemDbRow, ITEM_COLS};
use crate::modules::bills::domain::{BillAdjustmentRow, BillItemRow, BillRow};
use crate::modules::bills::dto::BillSortBy;
use crate::shared::enums::{BillStatus, PayerKind};

const WHERE_CLAUSE: &str = "\
    ($1::uuid IS NULL OR sb.payer_user_id = $1) \
    AND ($2::text IS NULL OR sb.payer_kind = $2) \
    AND ($3::uuid IS NULL OR EXISTS ( \
        SELECT 1 FROM student_bill_items sbi WHERE sbi.bill_id = sb.id AND sbi.fund_id = $3 \
    )) \
    AND ($4::uuid IS NULL OR sb.academic_year_id = $4) \
    AND ($5::uuid IS NULL OR sb.semester_id = $5) \
    AND ($6::text IS NULL OR sb.status = $6) \
    AND ($7::bool IS NOT TRUE OR (sb.due_date IS NOT NULL AND sb.due_date < $8 \
         AND sb.status IN ('OPEN', 'PARTIAL'))) \
    AND ($9::bool IS NULL OR sb.is_opening_balance = $9) \
    AND ($10::int IS NULL OR sb.period_year = $10) \
    AND ($11::int IS NULL OR sb.period_month = $11) \
    AND ($12::text IS NULL OR sb.bill_number ILIKE $12 ESCAPE '\\' \
         OR sb.payer_name_snapshot ILIKE $12 ESCAPE '\\' \
         OR sb.payer_code_snapshot ILIKE $12 ESCAPE '\\' \
         OR COALESCE(sb.note, '') ILIKE $12 ESCAPE '\\') \
    AND ($13::uuid[] IS NULL OR sb.payer_user_id = ANY($13))";

fn order_by_sql(sort_by: BillSortBy, sort_order: SortOrder) -> &'static str {
    match (sort_by, sort_order) {
        (BillSortBy::IssueDate, SortOrder::Asc) => "sb.issue_date ASC, sb.id ASC",
        (BillSortBy::IssueDate, SortOrder::Desc) => "sb.issue_date DESC, sb.id ASC",
        (BillSortBy::DueDate, SortOrder::Asc) => "sb.due_date ASC NULLS LAST, sb.id ASC",
        (BillSortBy::DueDate, SortOrder::Desc) => "sb.due_date DESC NULLS LAST, sb.id ASC",
        (BillSortBy::BillNumber, SortOrder::Asc) => "sb.bill_number ASC, sb.id ASC",
        (BillSortBy::BillNumber, SortOrder::Desc) => "sb.bill_number DESC, sb.id ASC",
        (BillSortBy::TotalAmount, SortOrder::Asc) => "sb.total_amount ASC, sb.id ASC",
        (BillSortBy::TotalAmount, SortOrder::Desc) => "sb.total_amount DESC, sb.id ASC",
        (BillSortBy::CreatedAt, SortOrder::Asc) => "sb.created_at ASC, sb.id ASC",
        (BillSortBy::CreatedAt, SortOrder::Desc) => "sb.created_at DESC, sb.id ASC",
    }
}

pub(in crate::modules::bills) async fn find_paginated(
    pool: &PgPool,
    filter: &ListBillsFilter,
) -> Result<(Vec<BillRow>, i64), AppError> {
    let payer_kind = filter.payer_kind.map(PayerKind::as_str);
    let status = filter.status.map(BillStatus::as_str);
    let count_sql = format!("SELECT COUNT(*) FROM student_bills sb WHERE {WHERE_CLAUSE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(filter.payer_user_id)
        .bind(payer_kind)
        .bind(filter.fund_id)
        .bind(filter.academic_year_id)
        .bind(filter.semester_id)
        .bind(status)
        .bind(filter.overdue_only)
        .bind(jiff_sqlx::Date::from(filter.today_wib))
        .bind(filter.is_opening_balance)
        .bind(filter.period_year)
        .bind(filter.period_month)
        .bind(filter.search_pattern.as_deref())
        .bind(filter.grade_payer_ids.as_deref())
        .fetch_one(pool)
        .await?;
    if total == 0 {
        return Ok((Vec::new(), 0));
    }

    let order_clause = order_by_sql(filter.sort_by, filter.sort_order);
    let list_sql = format!(
        "SELECT {BILL_COLS} FROM student_bills sb WHERE {WHERE_CLAUSE} \
         ORDER BY {order_clause} LIMIT $14 OFFSET $15"
    );
    let mut conn = pool.acquire().await?;
    let bills: Vec<BillDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind(filter.payer_user_id)
        .bind(payer_kind)
        .bind(filter.fund_id)
        .bind(filter.academic_year_id)
        .bind(filter.semester_id)
        .bind(status)
        .bind(filter.overdue_only)
        .bind(jiff_sqlx::Date::from(filter.today_wib))
        .bind(filter.is_opening_balance)
        .bind(filter.period_year)
        .bind(filter.period_month)
        .bind(filter.search_pattern.as_deref())
        .bind(filter.grade_payer_ids.as_deref())
        .bind(filter.limit)
        .bind(filter.offset)
        .fetch_all(&mut *conn)
        .await?;
    let assembled = attach_children_on_conn(&mut conn, bills).await?;
    Ok((assembled, total))
}

pub(in crate::modules::bills) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<BillRow>, AppError> {
    let mut conn = pool.acquire().await?;
    find_by_id_on_conn(&mut conn, id).await
}

pub(in crate::modules::bills) async fn find_by_id_on_conn(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<BillRow>, AppError> {
    let sql = format!("SELECT {BILL_COLS} FROM student_bills sb WHERE sb.id = $1");
    let row: Option<BillDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let Some(bill) = row else {
        return Ok(None);
    };
    let mut list = attach_children_on_conn(conn, vec![bill]).await?;
    Ok(list.pop())
}

pub(in crate::modules::bills) async fn find_by_id_for_update_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<BillRow>, AppError> {
    let locked: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM student_bills WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;
    if locked.is_none() {
        return Ok(None);
    }
    find_by_id_on_conn(&mut *tx, id).await
}

pub async fn lock_bills_for_update_tx(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[Uuid],
) -> Result<Vec<BillRow>, AppError> {
    let mut sorted = ids.to_vec();
    sorted.sort();
    sorted.dedup();
    if sorted.is_empty() {
        return Ok(Vec::new());
    }
    for &id in &sorted {
        let _: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM student_bills WHERE id = $1 FOR UPDATE")
                .bind(id)
                .fetch_optional(&mut **tx)
                .await?;
    }
    let sql = format!(
        "SELECT {BILL_COLS} FROM student_bills sb WHERE sb.id = ANY($1) ORDER BY sb.id ASC"
    );
    let rows: Vec<BillDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(&sorted)
        .fetch_all(&mut **tx)
        .await?;
    attach_children_on_conn(&mut *tx, rows).await
}

pub(super) async fn attach_children_on_conn(
    conn: &mut PgConnection,
    bills: Vec<BillDbRow>,
) -> Result<Vec<BillRow>, AppError> {
    if bills.is_empty() {
        return Ok(Vec::new());
    }
    let bill_ids: Vec<Uuid> = bills.iter().map(|b| b.id).collect();
    let item_sql = format!(
        "SELECT {ITEM_COLS} FROM student_bill_items \
         WHERE bill_id = ANY($1) ORDER BY created_at ASC, id ASC"
    );
    let raw_items: Vec<BillItemDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(item_sql))
        .bind(&bill_ids)
        .fetch_all(&mut *conn)
        .await?;
    let adj_sql = format!(
        "SELECT {ADJ_COLS} FROM student_bill_adjustments \
         WHERE bill_id = ANY($1) ORDER BY created_at ASC, id ASC"
    );
    let raw_adjs: Vec<BillAdjustmentDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(adj_sql))
        .bind(&bill_ids)
        .fetch_all(&mut *conn)
        .await?;

    let mut items_by_bill: HashMap<Uuid, Vec<BillItemRow>> = HashMap::new();
    for item in raw_items.into_iter().map(BillItemRow::from) {
        items_by_bill.entry(item.bill_id).or_default().push(item);
    }
    let mut adjs_by_bill: HashMap<Uuid, Vec<BillAdjustmentRow>> = HashMap::new();
    for raw_adj in raw_adjs {
        let adj = BillAdjustmentRow::try_from(raw_adj)?;
        adjs_by_bill.entry(adj.bill_id).or_default().push(adj);
    }

    bills
        .into_iter()
        .map(|b| {
            let items = items_by_bill.remove(&b.id).unwrap_or_default();
            let adjs = adjs_by_bill.remove(&b.id).unwrap_or_default();
            b.into_bill_row(items, adjs)
        })
        .collect()
}
