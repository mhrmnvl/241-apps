use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::reports::domain::SavingsAccountTotalsRecord;
use crate::modules::savings::SavingsTransactionRow;
use crate::shared::enums::{SavingsTxStatus, SavingsTxType};

#[derive(FromRow)]
struct SavingsAccountTotalsDbRow {
    id: Uuid,
    user_id: Uuid,
    current_balance: i64,
    is_active: bool,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
    total_deposits: i64,
    total_withdrawals: i64,
}

#[derive(FromRow)]
struct SavingsTxDbRow {
    id: Uuid,
    slip_number: String,
    savings_account_id: Uuid,
    transaction_date: jiff_sqlx::Date,
    tx_type: String,
    cash_account_id: Uuid,
    amount: i64,
    balance_after: i64,
    note: Option<String>,
    status: String,
    void_reason: Option<String>,
    voided_by_id: Option<Uuid>,
    voided_at: Option<jiff_sqlx::Timestamp>,
    processed_by_id: Uuid,
    journal_entry_id: Uuid,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

pub(in crate::modules::reports) async fn read_savings_accounts_with_totals(
    pool: &PgPool,
    user_ids: Option<&[Uuid]>,
    is_active: Option<bool>,
    as_of_date: Option<Date>,
) -> Result<Vec<SavingsAccountTotalsRecord>, AppError> {
    let rows: Vec<SavingsAccountTotalsDbRow> = sqlx::query_as(
        "SELECT ssa.id, ssa.user_id, ssa.current_balance, ssa.is_active, \
                ssa.created_at, ssa.updated_at, \
                COALESCE(SUM(CASE WHEN sst.type <> 'WITHDRAWAL' \
                  THEN sst.amount ELSE 0 END), 0)::BIGINT AS total_deposits, \
                COALESCE(SUM(CASE WHEN sst.type = 'WITHDRAWAL' \
                  THEN sst.amount ELSE 0 END), 0)::BIGINT AS total_withdrawals \
         FROM student_savings_accounts ssa \
         LEFT JOIN student_savings_transactions sst \
           ON sst.savings_account_id = ssa.id \
          AND sst.status = 'POSTED' \
          AND ($3::date IS NULL OR sst.transaction_date <= $3) \
         WHERE ($1::uuid[] IS NULL OR ssa.user_id = ANY($1)) \
           AND ($2::bool IS NULL OR ssa.is_active = $2) \
         GROUP BY ssa.id, ssa.user_id, ssa.current_balance, ssa.is_active, \
                  ssa.created_at, ssa.updated_at \
         ORDER BY ssa.created_at ASC, ssa.id ASC",
    )
    .bind(user_ids)
    .bind(is_active)
    .bind((as_of_date).map(jiff_sqlx::Date::from))
    .fetch_all(pool)
    .await?;

    let mut result = Vec::with_capacity(rows.len());
    for row in rows {
        if as_of_date.is_some() && row.total_deposits == 0 && row.total_withdrawals == 0 {
            continue;
        }
        let current_balance = if as_of_date.is_some() {
            row.total_deposits.saturating_sub(row.total_withdrawals)
        } else {
            row.current_balance
        };
        result.push(SavingsAccountTotalsRecord {
            id: row.id,
            user_id: row.user_id,
            current_balance,
            is_active: row.is_active,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
            total_deposits: row.total_deposits,
            total_withdrawals: row.total_withdrawals,
        });
    }
    Ok(result)
}

pub(in crate::modules::reports) async fn read_all_savings_transactions_by_account_id(
    pool: &PgPool,
    savings_account_id: Uuid,
    from_date: Option<Date>,
    to_date: Option<Date>,
) -> Result<Vec<SavingsTransactionRow>, AppError> {
    let rows: Vec<SavingsTxDbRow> = sqlx::query_as(
        "SELECT id, slip_number, savings_account_id, transaction_date, \
                type AS tx_type, cash_account_id, amount, balance_after, note, \
                status, void_reason, voided_by_id, voided_at, processed_by_id, journal_entry_id, \
                created_at, updated_at \
         FROM student_savings_transactions \
         WHERE savings_account_id = $1 \
           AND ($2::date IS NULL OR transaction_date >= $2) \
           AND ($3::date IS NULL OR transaction_date <= $3) \
         ORDER BY transaction_date ASC, created_at ASC, id ASC",
    )
    .bind(savings_account_id)
    .bind((from_date).map(jiff_sqlx::Date::from))
    .bind((to_date).map(jiff_sqlx::Date::from))
    .fetch_all(pool)
    .await?;

    rows.into_iter()
        .map(|row| {
            let tx_type: SavingsTxType = row
                .tx_type
                .parse()
                .map_err(|err| AppError::internal(format!("invalid savings tx type: {err}")))?;
            let status: SavingsTxStatus = row
                .status
                .parse()
                .map_err(|err| AppError::internal(format!("invalid savings tx status: {err}")))?;
            Ok(SavingsTransactionRow {
                id: row.id,
                slip_number: row.slip_number,
                savings_account_id: row.savings_account_id,
                transaction_date: row.transaction_date.to_jiff(),
                tx_type,
                cash_account_id: row.cash_account_id,
                amount: row.amount,
                balance_after: row.balance_after,
                note: row.note,
                status,
                void_reason: row.void_reason,
                voided_by_id: row.voided_by_id,
                voided_at: row.voided_at.map(jiff_sqlx::Timestamp::to_jiff),
                processed_by_id: row.processed_by_id,
                journal_entry_id: row.journal_entry_id,
                created_at: row.created_at.to_jiff(),
                updated_at: row.updated_at.to_jiff(),
            })
        })
        .collect()
}
