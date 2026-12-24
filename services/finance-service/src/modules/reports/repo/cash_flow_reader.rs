use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::reports::domain::RawCashFlowAggregate;
use crate::shared::enums::JournalSourceType;

const CASH_FLOW_AGG_SQL: &str = "SELECT COALESCE(orig.source_type, je.source_type) \
       AS effective_source_type, \
       tc.id AS category_id, \
       tc.code AS category_code, \
       tc.name AS category_name, \
       COALESCE(SUM(jl.debit - jl.credit), 0)::BIGINT AS net_amount \
 FROM journal_lines jl \
 JOIN journal_entries je ON je.id = jl.journal_entry_id \
 LEFT JOIN journal_entries orig ON orig.id = je.reverses_entry_id \
 JOIN cash_accounts ca ON ca.coa_account_id = jl.account_id AND ca.deleted_at IS NULL \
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
   AND ($3::uuid IS NULL OR jl.fund_id = $3) \
 GROUP BY COALESCE(orig.source_type, je.source_type), tc.id, tc.code, tc.name \
 ORDER BY effective_source_type ASC, tc.code ASC NULLS LAST";

#[derive(FromRow)]
struct CashFlowDbRow {
    effective_source_type: String,
    category_id: Option<Uuid>,
    category_code: Option<String>,
    category_name: Option<String>,
    net_amount: i64,
}

pub(in crate::modules::reports) async fn read_cash_flow(
    pool: &PgPool,
    date_from: Date,
    date_to: Date,
    fund_id: Option<Uuid>,
) -> Result<(i64, Vec<RawCashFlowAggregate>), AppError> {
    let opening_fut = sqlx::query_scalar::<_, i64>(
        "SELECT COALESCE(SUM(jl.debit - jl.credit), 0)::BIGINT \
         FROM journal_lines jl \
         JOIN journal_entries je ON je.id = jl.journal_entry_id \
         JOIN cash_accounts ca ON ca.coa_account_id = jl.account_id AND ca.deleted_at IS NULL \
         WHERE je.status IN ('POSTED', 'REVERSED') \
           AND je.entry_date < $1 \
           AND ($2::uuid IS NULL OR jl.fund_id = $2)",
    )
    .bind(jiff_sqlx::Date::from(date_from))
    .bind(fund_id)
    .fetch_one(pool);

    let flow_fut = sqlx::query_as::<_, CashFlowDbRow>(CASH_FLOW_AGG_SQL)
        .bind(jiff_sqlx::Date::from(date_from))
        .bind(jiff_sqlx::Date::from(date_to))
        .bind(fund_id)
        .fetch_all(pool);

    let (opening_cash, rows) = tokio::try_join!(opening_fut, flow_fut)?;
    let aggregates = rows
        .into_iter()
        .map(|row| {
            let effective_source_type: JournalSourceType = row
                .effective_source_type
                .parse()
                .map_err(|err| AppError::internal(format!("invalid source_type: {err}")))?;
            Ok(RawCashFlowAggregate {
                effective_source_type,
                category_id: row.category_id,
                category_code: row.category_code,
                category_name: row.category_name,
                net: row.net_amount,
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    Ok((opening_cash, aggregates))
}
