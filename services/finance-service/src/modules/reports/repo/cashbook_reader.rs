use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::reports::domain::RawCashbookLine;
use crate::shared::enums::{CategoryDirection, CategoryScope, JournalSourceType, JournalStatus};

const CASHBOOK_LINES_SQL: &str = "SELECT je.id AS journal_entry_id, \
       je.entry_number, \
       je.entry_date, \
       je.source_type, \
       je.status, \
       je.description, \
       jl.memo, \
       ca.id AS cash_account_id, \
       ca.code AS cash_account_code, \
       ca.name AS cash_account_name, \
       f.id AS fund_id, \
       f.code AS fund_code, \
       f.name AS fund_name, \
       tc.id AS category_id, \
       tc.code AS category_code, \
       tc.name AS category_name, \
       tc.direction AS category_direction, \
       tc.scope AS category_scope, \
       jl.debit, \
       jl.credit \
 FROM journal_lines jl \
 JOIN journal_entries je ON je.id = jl.journal_entry_id \
 JOIN cash_accounts ca ON ca.coa_account_id = jl.account_id AND ca.deleted_at IS NULL \
 LEFT JOIN funds f ON f.id = jl.fund_id \
 LEFT JOIN transaction_categories tc ON tc.id = COALESCE( \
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
 ) \
 WHERE je.status IN ('POSTED', 'REVERSED') \
   AND je.entry_date >= $1 \
   AND je.entry_date <= $2 \
   AND ($3::uuid IS NULL OR jl.account_id = $3) \
   AND ($4::uuid IS NULL OR jl.fund_id = $4) \
 ORDER BY je.entry_date ASC, je.created_at ASC, je.entry_number ASC, jl.line_order ASC";

#[derive(FromRow)]
struct CashLineDbRow {
    journal_entry_id: Uuid,
    entry_number: String,
    entry_date: jiff_sqlx::Date,
    source_type: String,
    status: String,
    description: String,
    memo: Option<String>,
    cash_account_id: Uuid,
    cash_account_code: String,
    cash_account_name: String,
    fund_id: Option<Uuid>,
    fund_code: Option<String>,
    fund_name: Option<String>,
    category_id: Option<Uuid>,
    category_code: Option<String>,
    category_name: Option<String>,
    category_direction: Option<String>,
    category_scope: Option<String>,
    debit: i64,
    credit: i64,
}

pub(in crate::modules::reports) async fn read_cashbook(
    pool: &PgPool,
    date_from: Date,
    date_to: Date,
    cash_coa_account_id: Option<Uuid>,
    fund_id: Option<Uuid>,
) -> Result<(i64, Vec<RawCashbookLine>), AppError> {
    let opening_fut = sqlx::query_scalar::<_, i64>(
        "SELECT COALESCE(SUM(jl.debit - jl.credit), 0)::BIGINT \
         FROM journal_lines jl \
         JOIN journal_entries je ON je.id = jl.journal_entry_id \
         JOIN cash_accounts ca ON ca.coa_account_id = jl.account_id AND ca.deleted_at IS NULL \
         WHERE je.status IN ('POSTED', 'REVERSED') \
           AND je.entry_date < $1 \
           AND ($2::uuid IS NULL OR jl.account_id = $2) \
           AND ($3::uuid IS NULL OR jl.fund_id = $3)",
    )
    .bind(jiff_sqlx::Date::from(date_from))
    .bind(cash_coa_account_id)
    .bind(fund_id)
    .fetch_one(pool);

    let lines_fut = sqlx::query_as::<_, CashLineDbRow>(CASHBOOK_LINES_SQL)
        .bind(jiff_sqlx::Date::from(date_from))
        .bind(jiff_sqlx::Date::from(date_to))
        .bind(cash_coa_account_id)
        .bind(fund_id)
        .fetch_all(pool);

    let (opening_balance, rows) = tokio::try_join!(opening_fut, lines_fut)?;
    let lines = rows
        .into_iter()
        .map(map_cash_line)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((opening_balance, lines))
}

fn map_cash_line(row: CashLineDbRow) -> Result<RawCashbookLine, AppError> {
    let source_type: JournalSourceType = row
        .source_type
        .parse()
        .map_err(|err| AppError::internal(format!("invalid source_type: {err}")))?;
    let status: JournalStatus = row
        .status
        .parse()
        .map_err(|err| AppError::internal(format!("invalid status: {err}")))?;
    let category_direction = row
        .category_direction
        .map(|s| s.parse::<CategoryDirection>())
        .transpose()
        .map_err(|err| AppError::internal(format!("invalid category_direction: {err}")))?;
    let category_scope = row
        .category_scope
        .map(|s| s.parse::<CategoryScope>())
        .transpose()
        .map_err(|err| AppError::internal(format!("invalid category_scope: {err}")))?;
    Ok(RawCashbookLine {
        journal_entry_id: row.journal_entry_id,
        entry_number: row.entry_number,
        entry_date: row.entry_date.to_jiff(),
        source_type,
        status,
        description: row.description,
        memo: row.memo,
        cash_account_id: row.cash_account_id,
        cash_account_code: row.cash_account_code,
        cash_account_name: row.cash_account_name,
        fund_id: row.fund_id,
        fund_code: row.fund_code,
        fund_name: row.fund_name,
        category_id: row.category_id,
        category_code: row.category_code,
        category_name: row.category_name,
        category_direction,
        category_scope,
        debit: row.debit,
        credit: row.credit,
    })
}
