use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};

use crate::modules::dashboard::domain::{
    DashboardDailyCashInflowRow, DashboardDailyPaymentAllocationRow, DashboardDailyReceiptSources,
    MonthlyFlowRawRow,
};

const MONTHLY_CASH_FLOW_SQL: &str = "WITH cash_lines AS ( \
   SELECT TO_CHAR(je.entry_date, 'YYYY-MM') AS month, \
          COALESCE( \
            jl.category_id, \
            ( \
              SELECT jl2.category_id \
              FROM journal_lines jl2 \
              WHERE jl2.journal_entry_id = jl.journal_entry_id \
                AND jl2.category_id IS NOT NULL \
                AND (jl.fund_id IS NULL OR jl2.fund_id = jl.fund_id) \
              ORDER BY jl2.line_order ASC \
              LIMIT 1 \
            ) \
          ) AS category_id, \
          COALESCE(orig.source_type, je.source_type) AS effective_source_type, \
          jl.debit, \
          jl.credit \
   FROM journal_lines jl \
   JOIN journal_entries je ON je.id = jl.journal_entry_id \
   LEFT JOIN journal_entries orig ON orig.id = je.reverses_entry_id \
   JOIN cash_accounts ca ON ca.coa_account_id = jl.account_id AND ca.deleted_at IS NULL \
   WHERE je.status IN ('POSTED', 'REVERSED') \
     AND je.entry_date >= $1 \
     AND je.entry_date < $2 \
 ) \
 SELECT cl.month, \
        COALESCE(SUM(CASE \
          WHEN cl.effective_source_type IN ('CASH_INFLOW', 'BILL_PAYMENT', 'ADMISSION_IMPORT') \
            OR (cl.effective_source_type = 'PAYROLL_IMPORT' AND tc.direction = 'INFLOW') \
          THEN cl.debit - cl.credit \
          ELSE 0 \
        END), 0)::BIGINT AS inflow, \
        COALESCE(SUM(CASE \
          WHEN cl.effective_source_type = 'CASH_OUTFLOW' \
            OR (cl.effective_source_type = 'PAYROLL_IMPORT' \
                AND (tc.direction IS NULL OR tc.direction = 'OUTFLOW')) \
          THEN cl.credit - cl.debit \
          ELSE 0 \
        END), 0)::BIGINT AS outflow \
 FROM cash_lines cl \
 LEFT JOIN transaction_categories tc ON tc.id = cl.category_id \
 GROUP BY cl.month \
 ORDER BY cl.month ASC";

#[derive(FromRow)]
struct MonthlyFlowDbRow {
    month: String,
    inflow: i64,
    outflow: i64,
}

#[derive(FromRow)]
struct DailyPaymentAllocDbRow {
    fee_type_code: String,
    fund_code: String,
    category_code: String,
    amount: i64,
}

#[derive(FromRow)]
struct DailyCashInflowDbRow {
    fund_code: String,
    category_code: String,
    amount: i64,
}

pub(in crate::modules::dashboard) async fn get_monthly_cash_flows(
    pool: &PgPool,
    date_from: Date,
    to_exclusive_date: Date,
) -> Result<Vec<MonthlyFlowRawRow>, AppError> {
    let rows: Vec<MonthlyFlowDbRow> = sqlx::query_as(MONTHLY_CASH_FLOW_SQL)
        .bind(jiff_sqlx::Date::from(date_from))
        .bind(jiff_sqlx::Date::from(to_exclusive_date))
        .fetch_all(pool)
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| MonthlyFlowRawRow {
            month: row.month,
            inflow: row.inflow,
            outflow: row.outflow,
        })
        .collect())
}

pub(in crate::modules::dashboard) async fn get_daily_receipt_sources(
    pool: &PgPool,
    target_date: Date,
) -> Result<DashboardDailyReceiptSources, AppError> {
    let payment_allocations = read_daily_payment_allocations(pool, target_date).await?;
    let cash_inflows = read_daily_cash_inflows(pool, target_date).await?;
    let admission_import_net = read_daily_admission_import_net(pool, target_date).await?;
    let savings_deposits = read_daily_savings_deposits(pool, target_date).await?;
    Ok(DashboardDailyReceiptSources {
        payment_allocations,
        cash_inflows,
        admission_import_net,
        savings_deposits,
    })
}

async fn read_daily_payment_allocations(
    pool: &PgPool,
    target_date: Date,
) -> Result<Vec<DashboardDailyPaymentAllocationRow>, AppError> {
    let rows: Vec<DailyPaymentAllocDbRow> = sqlx::query_as(
        "SELECT ft.code AS fee_type_code, f.code AS fund_code, \
                tc.code AS category_code, spa.amount \
         FROM student_payment_allocations spa \
         JOIN student_payments sp ON sp.id = spa.payment_id \
         JOIN student_bill_items sbi ON sbi.id = spa.bill_item_id \
         JOIN fee_types ft ON ft.id = sbi.fee_type_id \
         JOIN funds f ON f.id = sbi.fund_id \
         JOIN transaction_categories tc ON tc.id = sbi.category_id \
         WHERE sp.status = 'POSTED' AND sp.payment_date = $1",
    )
    .bind(jiff_sqlx::Date::from(target_date))
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| DashboardDailyPaymentAllocationRow {
            fee_type_code: row.fee_type_code,
            fund_code: row.fund_code,
            category_code: row.category_code,
            amount: row.amount,
        })
        .collect())
}

async fn read_daily_cash_inflows(
    pool: &PgPool,
    target_date: Date,
) -> Result<Vec<DashboardDailyCashInflowRow>, AppError> {
    let rows: Vec<DailyCashInflowDbRow> = sqlx::query_as(
        "SELECT f.code AS fund_code, tc.code AS category_code, ct.amount \
         FROM cash_transactions ct \
         JOIN funds f ON f.id = ct.fund_id \
         JOIN transaction_categories tc ON tc.id = ct.category_id \
         WHERE ct.status = 'APPROVED' AND ct.direction = 'INFLOW' \
           AND ct.transaction_date = $1",
    )
    .bind(jiff_sqlx::Date::from(target_date))
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| DashboardDailyCashInflowRow {
            fund_code: row.fund_code,
            category_code: row.category_code,
            amount: row.amount,
        })
        .collect())
}

async fn read_daily_admission_import_net(
    pool: &PgPool,
    target_date: Date,
) -> Result<i64, AppError> {
    let amount: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(jl.debit - jl.credit), 0)::BIGINT \
         FROM journal_lines jl \
         JOIN journal_entries je ON je.id = jl.journal_entry_id \
         LEFT JOIN journal_entries orig ON orig.id = je.reverses_entry_id \
         JOIN cash_accounts ca ON ca.coa_account_id = jl.account_id AND ca.deleted_at IS NULL \
         WHERE je.status IN ('POSTED', 'REVERSED') \
           AND je.entry_date = $1 \
           AND COALESCE(orig.source_type, je.source_type) = 'ADMISSION_IMPORT'",
    )
    .bind(jiff_sqlx::Date::from(target_date))
    .fetch_one(pool)
    .await?;
    Ok(amount)
}

async fn read_daily_savings_deposits(pool: &PgPool, target_date: Date) -> Result<i64, AppError> {
    let amount: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount), 0)::BIGINT \
         FROM student_savings_transactions \
         WHERE status = 'POSTED' AND type = 'DEPOSIT' AND transaction_date = $1",
    )
    .bind(jiff_sqlx::Date::from(target_date))
    .fetch_one(pool)
    .await?;
    Ok(amount)
}
