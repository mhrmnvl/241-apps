use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::reports::domain::{RawActivityAggregate, RawRestrictedAccountAggregate};
use crate::shared::enums::{AccountType, FundRestriction, JournalSourceType, NormalBalance};

#[derive(FromRow)]
struct BeginningNetAssetDbRow {
    restriction: String,
    net_amount: i64,
}

#[derive(FromRow)]
struct ActivityAggDbRow {
    account_id: Uuid,
    account_code: String,
    account_name: String,
    account_type: String,
    normal_balance: String,
    restriction: String,
    effective_source_type: String,
    debit: i64,
    credit: i64,
}

#[derive(FromRow)]
struct BalanceSheetAggDbRow {
    account_id: Uuid,
    account_code: String,
    account_name: String,
    account_type: String,
    normal_balance: String,
    restriction: String,
    debit: i64,
    credit: i64,
}

const ACTIVITY_BEGINNING_SQL: &str = "SELECT COALESCE(f.restriction, 'UNRESTRICTED') AS restriction, \
        COALESCE(SUM(jl.credit - jl.debit), 0)::BIGINT AS net_amount \
 FROM journal_lines jl \
 JOIN journal_entries je ON je.id = jl.journal_entry_id \
 JOIN accounts a ON a.id = jl.account_id \
 LEFT JOIN funds f ON f.id = jl.fund_id \
 WHERE je.status IN ('POSTED', 'REVERSED') \
   AND je.entry_date < $1 \
   AND a.type IN ('NET_ASSET', 'REVENUE', 'EXPENSE') \
 GROUP BY COALESCE(f.restriction, 'UNRESTRICTED')";

const ACTIVITY_PERIOD_SQL: &str = "SELECT a.id AS account_id, a.code AS account_code, \
        a.name AS account_name, a.type AS account_type, a.normal_balance, \
        COALESCE(f.restriction, 'UNRESTRICTED') AS restriction, \
        COALESCE(orig.source_type, je.source_type) AS effective_source_type, \
        COALESCE(SUM(jl.debit), 0)::BIGINT AS debit, \
        COALESCE(SUM(jl.credit), 0)::BIGINT AS credit \
 FROM journal_lines jl \
 JOIN journal_entries je ON je.id = jl.journal_entry_id \
 LEFT JOIN journal_entries orig ON orig.id = je.reverses_entry_id \
 JOIN accounts a ON a.id = jl.account_id \
 LEFT JOIN funds f ON f.id = jl.fund_id \
 WHERE je.status IN ('POSTED', 'REVERSED') \
   AND je.entry_date >= $1 \
   AND je.entry_date <= $2 \
   AND a.type IN ('REVENUE', 'EXPENSE', 'NET_ASSET') \
 GROUP BY a.id, a.code, a.name, a.type, a.normal_balance, \
          COALESCE(f.restriction, 'UNRESTRICTED'), \
          COALESCE(orig.source_type, je.source_type) \
 ORDER BY a.code ASC";

pub(in crate::modules::reports) async fn read_activity(
    pool: &PgPool,
    from_date: Date,
    to_date: Date,
) -> Result<(i64, i64, Vec<RawActivityAggregate>), AppError> {
    let beg_fut = sqlx::query_as::<_, BeginningNetAssetDbRow>(ACTIVITY_BEGINNING_SQL)
        .bind(jiff_sqlx::Date::from(from_date))
        .fetch_all(pool);
    let period_fut = sqlx::query_as::<_, ActivityAggDbRow>(ACTIVITY_PERIOD_SQL)
        .bind(jiff_sqlx::Date::from(from_date))
        .bind(jiff_sqlx::Date::from(to_date))
        .fetch_all(pool);
    let (beginning_rows, period_rows) = tokio::try_join!(beg_fut, period_fut)?;

    let mut unrestricted: i64 = 0;
    let mut restricted: i64 = 0;
    for row in beginning_rows {
        let rest: FundRestriction = row
            .restriction
            .parse()
            .map_err(|err| AppError::internal(format!("invalid restriction: {err}")))?;
        match rest {
            FundRestriction::Restricted => restricted = restricted.saturating_add(row.net_amount),
            FundRestriction::Unrestricted => {
                unrestricted = unrestricted.saturating_add(row.net_amount);
            }
        }
    }
    let aggregates = period_rows
        .into_iter()
        .map(map_activity_row)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((unrestricted, restricted, aggregates))
}

fn map_activity_row(row: ActivityAggDbRow) -> Result<RawActivityAggregate, AppError> {
    let account_type: AccountType = row
        .account_type
        .parse()
        .map_err(|err| AppError::internal(format!("invalid account_type: {err}")))?;
    let normal_balance: NormalBalance = row
        .normal_balance
        .parse()
        .map_err(|err| AppError::internal(format!("invalid normal_balance: {err}")))?;
    let restriction: FundRestriction = row
        .restriction
        .parse()
        .map_err(|err| AppError::internal(format!("invalid restriction: {err}")))?;
    let effective_source_type: JournalSourceType = row
        .effective_source_type
        .parse()
        .map_err(|err| AppError::internal(format!("invalid source_type: {err}")))?;
    Ok(RawActivityAggregate {
        account: RawRestrictedAccountAggregate {
            account_id: row.account_id,
            account_code: row.account_code,
            account_name: row.account_name,
            account_type,
            normal_balance,
            restriction,
            debit: row.debit,
            credit: row.credit,
        },
        effective_source_type,
    })
}

pub(in crate::modules::reports) async fn read_balance_sheet(
    pool: &PgPool,
    as_of_date: Date,
) -> Result<Vec<RawRestrictedAccountAggregate>, AppError> {
    let rows: Vec<BalanceSheetAggDbRow> = sqlx::query_as(
        "SELECT a.id AS account_id, a.code AS account_code, a.name AS account_name, \
                a.type AS account_type, a.normal_balance, \
                COALESCE(f.restriction, 'UNRESTRICTED') AS restriction, \
                COALESCE(SUM(jl.debit), 0)::BIGINT AS debit, \
                COALESCE(SUM(jl.credit), 0)::BIGINT AS credit \
         FROM journal_lines jl \
         JOIN journal_entries je ON je.id = jl.journal_entry_id \
         JOIN accounts a ON a.id = jl.account_id \
         LEFT JOIN funds f ON f.id = jl.fund_id \
         WHERE je.status IN ('POSTED', 'REVERSED') \
           AND je.entry_date <= $1 \
         GROUP BY a.id, a.code, a.name, a.type, a.normal_balance, \
                  COALESCE(f.restriction, 'UNRESTRICTED') \
         ORDER BY a.code ASC",
    )
    .bind(jiff_sqlx::Date::from(as_of_date))
    .fetch_all(pool)
    .await?;

    rows.into_iter()
        .map(|row| {
            let account_type: AccountType = row
                .account_type
                .parse()
                .map_err(|err| AppError::internal(format!("invalid account_type: {err}")))?;
            let normal_balance: NormalBalance = row
                .normal_balance
                .parse()
                .map_err(|err| AppError::internal(format!("invalid normal_balance: {err}")))?;
            let restriction: FundRestriction = row
                .restriction
                .parse()
                .map_err(|err| AppError::internal(format!("invalid restriction: {err}")))?;
            Ok(RawRestrictedAccountAggregate {
                account_id: row.account_id,
                account_code: row.account_code,
                account_name: row.account_name,
                account_type,
                normal_balance,
                restriction,
                debit: row.debit,
                credit: row.credit,
            })
        })
        .collect()
}
