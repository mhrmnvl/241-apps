use std::collections::HashMap;

use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::reports::domain::{RawGeneralLedgerAccountInput, RawGeneralLedgerLine};
use crate::shared::enums::{AccountType, JournalSourceType, JournalStatus, NormalBalance};

#[derive(FromRow)]
struct GlOpeningDbRow {
    account_id: Uuid,
    account_code: String,
    account_name: String,
    account_type: String,
    normal_balance: String,
    opening_debit: i64,
    opening_credit: i64,
}

#[derive(FromRow)]
struct GlLineDbRow {
    account_id: Uuid,
    account_code: String,
    account_name: String,
    account_type: String,
    normal_balance: String,
    journal_entry_id: Uuid,
    entry_number: String,
    entry_date: jiff_sqlx::Date,
    source_type: String,
    status: String,
    description: String,
    memo: Option<String>,
    fund_id: Option<Uuid>,
    fund_code: Option<String>,
    fund_name: Option<String>,
    debit: i64,
    credit: i64,
}

pub(in crate::modules::reports) async fn read_general_ledger(
    pool: &PgPool,
    from_date: Date,
    to_date: Date,
    account_id: Option<Uuid>,
    fund_id: Option<Uuid>,
) -> Result<Vec<RawGeneralLedgerAccountInput>, AppError> {
    let opening_fut = sqlx::query_as::<_, GlOpeningDbRow>(
        "SELECT a.id AS account_id, a.code AS account_code, a.name AS account_name, \
                a.type AS account_type, a.normal_balance, \
                COALESCE(SUM(jl.debit), 0)::BIGINT AS opening_debit, \
                COALESCE(SUM(jl.credit), 0)::BIGINT AS opening_credit \
         FROM journal_lines jl \
         JOIN journal_entries je ON je.id = jl.journal_entry_id \
         JOIN accounts a ON a.id = jl.account_id \
         WHERE je.status IN ('POSTED', 'REVERSED') \
           AND je.entry_date < $1 \
           AND ($2::uuid IS NULL OR jl.account_id = $2) \
           AND ($3::uuid IS NULL OR jl.fund_id = $3) \
         GROUP BY a.id, a.code, a.name, a.type, a.normal_balance",
    )
    .bind(jiff_sqlx::Date::from(from_date))
    .bind(account_id)
    .bind(fund_id)
    .fetch_all(pool);

    let lines_fut = sqlx::query_as::<_, GlLineDbRow>(
        "SELECT a.id AS account_id, a.code AS account_code, a.name AS account_name, \
                a.type AS account_type, a.normal_balance, \
                je.id AS journal_entry_id, je.entry_number, je.entry_date, \
                je.source_type, je.status, je.description, jl.memo, \
                f.id AS fund_id, f.code AS fund_code, f.name AS fund_name, \
                jl.debit, jl.credit \
         FROM journal_lines jl \
         JOIN journal_entries je ON je.id = jl.journal_entry_id \
         JOIN accounts a ON a.id = jl.account_id \
         LEFT JOIN funds f ON f.id = jl.fund_id \
         WHERE je.status IN ('POSTED', 'REVERSED') \
           AND je.entry_date >= $1 \
           AND je.entry_date <= $2 \
           AND ($3::uuid IS NULL OR jl.account_id = $3) \
           AND ($4::uuid IS NULL OR jl.fund_id = $4) \
         ORDER BY a.code ASC, je.entry_date ASC, je.created_at ASC, \
                  je.entry_number ASC, jl.line_order ASC",
    )
    .bind(jiff_sqlx::Date::from(from_date))
    .bind(jiff_sqlx::Date::from(to_date))
    .bind(account_id)
    .bind(fund_id)
    .fetch_all(pool);

    let (opening_rows, line_rows) = tokio::try_join!(opening_fut, lines_fut)?;
    assemble_gl_accounts(opening_rows, line_rows)
}

fn assemble_gl_accounts(
    opening_rows: Vec<GlOpeningDbRow>,
    line_rows: Vec<GlLineDbRow>,
) -> Result<Vec<RawGeneralLedgerAccountInput>, AppError> {
    let mut map: HashMap<Uuid, RawGeneralLedgerAccountInput> = HashMap::new();
    for row in opening_rows {
        if row.opening_debit == 0 && row.opening_credit == 0 {
            continue;
        }
        let (account_type, normal_balance) =
            parse_account_meta(&row.account_type, &row.normal_balance)?;
        map.insert(
            row.account_id,
            RawGeneralLedgerAccountInput {
                account_id: row.account_id,
                account_code: row.account_code,
                account_name: row.account_name,
                account_type,
                normal_balance,
                opening_debit: row.opening_debit,
                opening_credit: row.opening_credit,
                lines: Vec::new(),
            },
        );
    }
    for row in line_rows {
        ingest_gl_line(&mut map, row)?;
    }
    let mut accounts: Vec<RawGeneralLedgerAccountInput> = map.into_values().collect();
    accounts.sort_by(|left, right| left.account_code.cmp(&right.account_code));
    Ok(accounts)
}

fn ingest_gl_line(
    map: &mut HashMap<Uuid, RawGeneralLedgerAccountInput>,
    row: GlLineDbRow,
) -> Result<(), AppError> {
    let (account_type, normal_balance) =
        parse_account_meta(&row.account_type, &row.normal_balance)?;
    let source_type: JournalSourceType = row
        .source_type
        .parse()
        .map_err(|err| AppError::internal(format!("invalid source_type: {err}")))?;
    let status: JournalStatus = row
        .status
        .parse()
        .map_err(|err| AppError::internal(format!("invalid status: {err}")))?;
    let bucket = map
        .entry(row.account_id)
        .or_insert_with(|| RawGeneralLedgerAccountInput {
            account_id: row.account_id,
            account_code: row.account_code,
            account_name: row.account_name,
            account_type,
            normal_balance,
            opening_debit: 0,
            opening_credit: 0,
            lines: Vec::new(),
        });
    bucket.lines.push(RawGeneralLedgerLine {
        journal_entry_id: row.journal_entry_id,
        entry_number: row.entry_number,
        entry_date: row.entry_date.to_jiff(),
        source_type,
        status,
        description: row.description,
        memo: row.memo,
        fund_id: row.fund_id,
        fund_code: row.fund_code,
        fund_name: row.fund_name,
        debit: row.debit,
        credit: row.credit,
    });
    Ok(())
}

pub(super) fn parse_account_meta(
    account_type_raw: &str,
    normal_balance_raw: &str,
) -> Result<(AccountType, NormalBalance), AppError> {
    let account_type = account_type_raw
        .parse()
        .map_err(|err| AppError::internal(format!("invalid account_type: {err}")))?;
    let normal_balance = normal_balance_raw
        .parse()
        .map_err(|err| AppError::internal(format!("invalid normal_balance: {err}")))?;
    Ok((account_type, normal_balance))
}
