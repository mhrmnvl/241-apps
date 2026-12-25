use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::gl_reader::parse_account_meta;
use crate::modules::reports::domain::RawTrialBalanceRow;

#[derive(FromRow)]
struct TrialBalanceDbRow {
    account_id: Uuid,
    account_code: String,
    account_name: String,
    account_type: String,
    normal_balance: String,
    opening_debit: i64,
    opening_credit: i64,
    period_debit: i64,
    period_credit: i64,
}

pub(in crate::modules::reports) async fn read_trial_balance(
    pool: &PgPool,
    from_date: Option<Date>,
    as_of_date: Date,
    fund_id: Option<Uuid>,
) -> Result<Vec<RawTrialBalanceRow>, AppError> {
    let rows: Vec<TrialBalanceDbRow> = sqlx::query_as(
        "SELECT a.id AS account_id, a.code AS account_code, a.name AS account_name, \
                a.type AS account_type, a.normal_balance, \
                COALESCE(SUM(CASE \
                  WHEN $1::date IS NOT NULL AND je.entry_date < $1 \
                  THEN jl.debit ELSE 0 END), 0)::BIGINT AS opening_debit, \
                COALESCE(SUM(CASE \
                  WHEN $1::date IS NOT NULL AND je.entry_date < $1 \
                  THEN jl.credit ELSE 0 END), 0)::BIGINT AS opening_credit, \
                COALESCE(SUM(CASE \
                  WHEN $1::date IS NULL OR je.entry_date >= $1 \
                  THEN jl.debit ELSE 0 END), 0)::BIGINT AS period_debit, \
                COALESCE(SUM(CASE \
                  WHEN $1::date IS NULL OR je.entry_date >= $1 \
                  THEN jl.credit ELSE 0 END), 0)::BIGINT AS period_credit \
         FROM journal_lines jl \
         JOIN journal_entries je ON je.id = jl.journal_entry_id \
         JOIN accounts a ON a.id = jl.account_id \
         WHERE je.status IN ('POSTED', 'REVERSED') \
           AND je.entry_date <= $2 \
           AND ($3::uuid IS NULL OR jl.fund_id = $3) \
         GROUP BY a.id, a.code, a.name, a.type, a.normal_balance \
         ORDER BY a.code ASC",
    )
    .bind((from_date).map(jiff_sqlx::Date::from))
    .bind(jiff_sqlx::Date::from(as_of_date))
    .bind(fund_id)
    .fetch_all(pool)
    .await?;

    rows.into_iter()
        .map(|row| {
            let (account_type, normal_balance) =
                parse_account_meta(&row.account_type, &row.normal_balance)?;
            Ok(RawTrialBalanceRow {
                account_id: row.account_id,
                account_code: row.account_code,
                account_name: row.account_name,
                account_type,
                normal_balance,
                opening_debit: row.opening_debit,
                opening_credit: row.opening_credit,
                period_debit: row.period_debit,
                period_credit: row.period_credit,
            })
        })
        .collect()
}
