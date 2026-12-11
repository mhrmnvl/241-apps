use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgExecutor};
use uuid::Uuid;

use crate::modules::budgets::domain::CashRealizationAggregateRow;
use crate::shared::enums::{CategoryDirection, FundKind, FundRestriction};

const CASH_REALIZATION_SQL: &str = "WITH cash_lines AS ( \
   SELECT jl.fund_id, \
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
     AND je.entry_date <= $2 \
     AND COALESCE(orig.source_type, je.source_type) IN ( \
       'CASH_INFLOW', \
       'BILL_PAYMENT', \
       'ADMISSION_IMPORT', \
       'CASH_OUTFLOW', \
       'PAYROLL_IMPORT' \
     ) \
 ) \
 SELECT cl.fund_id, \
        f.code AS fund_code, \
        f.name AS fund_name, \
        f.kind AS fund_kind, \
        f.restriction AS fund_restriction, \
        cl.category_id, \
        tc.code AS category_code, \
        tc.name AS category_name, \
        tc.direction AS category_direction, \
        COALESCE(SUM(CASE \
          WHEN cl.effective_source_type IN ('CASH_INFLOW', 'BILL_PAYMENT', 'ADMISSION_IMPORT') \
            OR (cl.effective_source_type = 'PAYROLL_IMPORT' AND tc.direction = 'INFLOW') \
          THEN cl.debit - cl.credit \
          ELSE 0 \
        END), 0)::BIGINT AS inflow_realized, \
        COALESCE(SUM(CASE \
          WHEN cl.effective_source_type = 'CASH_OUTFLOW' \
            OR (cl.effective_source_type = 'PAYROLL_IMPORT' AND tc.direction = 'OUTFLOW') \
          THEN cl.credit - cl.debit \
          ELSE 0 \
        END), 0)::BIGINT AS outflow_realized \
 FROM cash_lines cl \
 JOIN funds f ON f.id = cl.fund_id \
 JOIN transaction_categories tc ON tc.id = cl.category_id \
 GROUP BY cl.fund_id, f.code, f.name, f.kind, f.restriction, \
          cl.category_id, tc.code, tc.name, tc.direction \
 ORDER BY f.code ASC, tc.direction ASC, tc.code ASC";

const CATEGORY_OUTFLOW_REALIZED_SQL: &str = "WITH outflow_cash_lines AS ( \
   SELECT COALESCE( \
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
          jl.debit, \
          jl.credit \
   FROM journal_lines jl \
   JOIN journal_entries je ON je.id = jl.journal_entry_id \
   LEFT JOIN journal_entries orig ON orig.id = je.reverses_entry_id \
   JOIN cash_accounts ca ON ca.coa_account_id = jl.account_id AND ca.deleted_at IS NULL \
   WHERE je.status IN ('POSTED', 'REVERSED') \
     AND je.entry_date >= $1 \
     AND je.entry_date <= $2 \
     AND jl.fund_id = $3 \
     AND COALESCE(orig.source_type, je.source_type) IN ('CASH_OUTFLOW', 'PAYROLL_IMPORT') \
 ) \
 SELECT COALESCE(SUM(credit - debit), 0)::BIGINT AS realized \
 FROM outflow_cash_lines \
 WHERE category_id = $4";

#[derive(FromRow)]
struct CashRealizationSqlRow {
    fund_id: Uuid,
    fund_code: String,
    fund_name: String,
    fund_kind: String,
    fund_restriction: String,
    category_id: Uuid,
    category_code: String,
    category_name: String,
    category_direction: String,
    inflow_realized: i64,
    outflow_realized: i64,
}

impl TryFrom<CashRealizationSqlRow> for CashRealizationAggregateRow {
    type Error = AppError;

    fn try_from(row: CashRealizationSqlRow) -> Result<Self, Self::Error> {
        let fund_kind: FundKind = row
            .fund_kind
            .parse()
            .map_err(|err| AppError::internal(format!("invalid fund kind: {err}")))?;
        let fund_restriction: FundRestriction = row
            .fund_restriction
            .parse()
            .map_err(|err| AppError::internal(format!("invalid fund restriction: {err}")))?;
        let category_direction: CategoryDirection = row
            .category_direction
            .parse()
            .map_err(|err| AppError::internal(format!("invalid category direction: {err}")))?;
        Ok(Self {
            fund_id: row.fund_id,
            fund_code: row.fund_code,
            fund_name: row.fund_name,
            fund_kind,
            fund_restriction,
            category_id: row.category_id,
            category_code: row.category_code,
            category_name: row.category_name,
            category_direction,
            inflow_realized: row.inflow_realized,
            outflow_realized: row.outflow_realized,
        })
    }
}

pub(in crate::modules::budgets) async fn read_cash_realization<'e, E>(
    executor: E,
    start_date: Date,
    end_date: Date,
) -> Result<Vec<CashRealizationAggregateRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let rows: Vec<CashRealizationSqlRow> = sqlx::query_as(CASH_REALIZATION_SQL)
        .bind(jiff_sqlx::Date::from(start_date))
        .bind(jiff_sqlx::Date::from(end_date))
        .fetch_all(executor)
        .await?;

    rows.into_iter()
        .map(CashRealizationAggregateRow::try_from)
        .collect()
}

pub(in crate::modules::budgets) async fn read_category_outflow_realized_tx<'e, E>(
    executor: E,
    start_date: Date,
    end_date: Date,
    fund_id: Uuid,
    category_id: Uuid,
) -> Result<i64, AppError>
where
    E: PgExecutor<'e>,
{
    let realized: i64 = sqlx::query_scalar(CATEGORY_OUTFLOW_REALIZED_SQL)
        .bind(jiff_sqlx::Date::from(start_date))
        .bind(jiff_sqlx::Date::from(end_date))
        .bind(fund_id)
        .bind(category_id)
        .fetch_one(executor)
        .await?;
    Ok(realized)
}
