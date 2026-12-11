use std::collections::HashSet;

use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgExecutor, PgPool};
use uuid::Uuid;

use super::reader::attach_children_on_conn;
use super::rows::{BILL_COLS, BillDbRow};
use crate::modules::bills::domain::{BillRow, PayerReceivablesSummary, ReceivablesSummary};

#[derive(FromRow)]
struct ReceivablesRow {
    total_receivables: i64,
    overdue_receivables: i64,
}

#[derive(FromRow)]
struct PayerReceivablesRow {
    running_remaining: i64,
    overdue_remaining: i64,
    unpaid_count: i64,
}

pub(in crate::modules::bills) async fn find_monthly_billed_payer_user_ids<'e, E>(
    executor: E,
    fee_type_id: Uuid,
    period_year: i32,
    period_month: i32,
    payer_user_ids: &[Uuid],
) -> Result<HashSet<Uuid>, AppError>
where
    E: PgExecutor<'e>,
{
    if payer_user_ids.is_empty() {
        return Ok(HashSet::new());
    }
    let rows: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT payer_user_id FROM student_bill_items \
         WHERE fee_type_id = $1 AND period_year = $2 AND period_month = $3 \
           AND is_voided = false AND payer_user_id = ANY($4)",
    )
    .bind(fee_type_id)
    .bind(period_year)
    .bind(period_month)
    .bind(payer_user_ids)
    .fetch_all(executor)
    .await?;
    Ok(rows.into_iter().collect())
}

pub async fn get_receivables_summary(
    pool: &PgPool,
    today_wib: Date,
) -> Result<ReceivablesSummary, AppError> {
    let row: ReceivablesRow = sqlx::query_as(
        "SELECT \
            COALESCE(SUM(total_amount - waived_amount - written_off_amount - paid_amount), 0)::BIGINT \
                AS total_receivables, \
            COALESCE(SUM(CASE \
                WHEN due_date IS NOT NULL AND due_date < $1 \
                THEN total_amount - waived_amount - written_off_amount - paid_amount \
                ELSE 0 \
            END), 0)::BIGINT AS overdue_receivables \
         FROM student_bills \
         WHERE status IN ('OPEN', 'PARTIAL') \
           AND (total_amount - waived_amount - written_off_amount - paid_amount) > 0",
    )
    .bind(jiff_sqlx::Date::from(today_wib))
    .fetch_one(pool)
    .await?;
    Ok(ReceivablesSummary {
        total_receivables: row.total_receivables,
        overdue_receivables: row.overdue_receivables,
    })
}

pub async fn get_payer_receivables_summary(
    pool: &PgPool,
    payer_user_id: Uuid,
    today_wib: Date,
) -> Result<PayerReceivablesSummary, AppError> {
    let row: PayerReceivablesRow = sqlx::query_as(
        "SELECT \
            COALESCE(SUM(CASE \
                WHEN due_date IS NULL OR due_date >= $2 \
                THEN total_amount - waived_amount - written_off_amount - paid_amount \
                ELSE 0 \
            END), 0)::BIGINT AS running_remaining, \
            COALESCE(SUM(CASE \
                WHEN due_date IS NOT NULL AND due_date < $2 \
                THEN total_amount - waived_amount - written_off_amount - paid_amount \
                ELSE 0 \
            END), 0)::BIGINT AS overdue_remaining, \
            COUNT(*)::BIGINT AS unpaid_count \
         FROM student_bills \
         WHERE payer_user_id = $1 \
           AND status IN ('OPEN', 'PARTIAL') \
           AND (total_amount - waived_amount - written_off_amount - paid_amount) > 0",
    )
    .bind(payer_user_id)
    .bind(jiff_sqlx::Date::from(today_wib))
    .fetch_one(pool)
    .await?;
    Ok(PayerReceivablesSummary {
        running_installment_remaining: row.running_remaining,
        overdue_amount: row.overdue_remaining,
        total_remaining: row.running_remaining + row.overdue_remaining,
        unpaid_bill_count: row.unpaid_count,
    })
}

pub async fn list_bills_for_payer(
    pool: &PgPool,
    payer_user_id: Uuid,
    academic_year_id: Option<Uuid>,
    fund_id: Option<Uuid>,
) -> Result<Vec<BillRow>, AppError> {
    let sql = format!(
        "SELECT {BILL_COLS} FROM student_bills sb \
         WHERE sb.payer_user_id = $1 \
           AND ($2::uuid IS NULL OR sb.academic_year_id = $2) \
           AND ($3::uuid IS NULL OR EXISTS ( \
               SELECT 1 FROM student_bill_items sbi WHERE sbi.bill_id = sb.id AND sbi.fund_id = $3 \
           )) \
         ORDER BY sb.issue_date ASC, sb.created_at ASC, sb.id ASC"
    );
    let mut conn = pool.acquire().await?;
    let rows: Vec<BillDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(payer_user_id)
        .bind(academic_year_id)
        .bind(fund_id)
        .fetch_all(&mut *conn)
        .await?;
    attach_children_on_conn(&mut conn, rows).await
}

pub async fn find_bills_by_ids(pool: &PgPool, ids: &[Uuid]) -> Result<Vec<BillRow>, AppError> {
    let mut unique = ids.to_vec();
    unique.sort();
    unique.dedup();
    if unique.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "SELECT {BILL_COLS} FROM student_bills sb WHERE sb.id = ANY($1) ORDER BY sb.id ASC"
    );
    let mut conn = pool.acquire().await?;
    let rows: Vec<BillDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(&unique)
        .fetch_all(&mut *conn)
        .await?;
    attach_children_on_conn(&mut conn, rows).await
}
