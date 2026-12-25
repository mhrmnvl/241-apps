use platform_core::error::AppError;
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use super::{
    ACCOUNT_COLS, CreateSavingsTxRepoInput, SavingsAccountDbRow, SavingsTransactionDbRow, TX_COLS,
};
use crate::modules::savings::domain::{
    PostedSavingsTxEntry, SavingsAccountRow, SavingsTransactionRow,
    compute_savings_running_balances,
};
use crate::shared::enums::SavingsTxType;

#[derive(FromRow)]
struct PostedTxRunningRow {
    id: Uuid,
    #[sqlx(rename = "type")]
    tx_type: String,
    amount: i64,
    balance_after: i64,
}

pub(in crate::modules::savings) async fn find_or_create_account_for_update_tx(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
) -> Result<SavingsAccountRow, AppError> {
    sqlx::query(
        "INSERT INTO student_savings_accounts (id, user_id, current_balance, is_active) \
         VALUES ($1, $2, 0, true) \
         ON CONFLICT (user_id) DO NOTHING",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .execute(&mut **tx)
    .await?;
    let sql = format!(
        "SELECT {ACCOUNT_COLS} FROM student_savings_accounts WHERE user_id = $1 FOR UPDATE"
    );
    let row: SavingsAccountDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .fetch_one(&mut **tx)
        .await?;
    Ok(SavingsAccountRow::from(row))
}

pub(in crate::modules::savings) async fn record_transaction_and_recalculate_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &CreateSavingsTxRepoInput,
) -> Result<SavingsTransactionRow, AppError> {
    sqlx::query(
        "INSERT INTO student_savings_transactions \
            (id, slip_number, savings_account_id, transaction_date, type, cash_account_id, \
             amount, balance_after, note, status, processed_by_id, journal_entry_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, 'POSTED', $10, $11)",
    )
    .bind(input.id)
    .bind(&input.slip_number)
    .bind(input.savings_account_id)
    .bind(jiff_sqlx::Date::from(input.transaction_date))
    .bind(input.tx_type.as_str())
    .bind(input.cash_account_id)
    .bind(input.amount)
    .bind(input.balance_after)
    .bind(input.note.as_deref())
    .bind(input.processed_by_id)
    .bind(input.journal_entry_id)
    .execute(&mut **tx)
    .await?;

    recalculate_posted_balances_tx(tx, input.savings_account_id).await?;
    load_tx_by_id_tx(tx, input.id).await
}

pub(in crate::modules::savings) async fn mark_voided_and_recalculate_tx(
    tx: &mut Transaction<'_, Postgres>,
    tx_id: Uuid,
    savings_account_id: Uuid,
    void_reason: &str,
    actor_id: Uuid,
) -> Result<SavingsTransactionRow, AppError> {
    sqlx::query(
        "UPDATE student_savings_transactions \
         SET status = 'VOIDED', void_reason = $2, voided_by_id = $3, voided_at = NOW(), \
             updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(tx_id)
    .bind(void_reason)
    .bind(actor_id)
    .execute(&mut **tx)
    .await?;

    recalculate_posted_balances_tx(tx, savings_account_id).await?;
    load_tx_by_id_tx(tx, tx_id).await
}

async fn recalculate_posted_balances_tx(
    tx: &mut Transaction<'_, Postgres>,
    savings_account_id: Uuid,
) -> Result<(), AppError> {
    let rows: Vec<PostedTxRunningRow> = sqlx::query_as(
        "SELECT id, type, amount, balance_after \
         FROM student_savings_transactions \
         WHERE savings_account_id = $1 AND status = 'POSTED' \
         ORDER BY transaction_date ASC, created_at ASC, id ASC",
    )
    .bind(savings_account_id)
    .fetch_all(&mut **tx)
    .await?;

    let entries = rows
        .into_iter()
        .map(|r| {
            let tx_type: SavingsTxType = r
                .tx_type
                .parse()
                .map_err(|err| AppError::internal(format!("invalid savings tx type: {err}")))?;
            Ok(PostedSavingsTxEntry {
                id: r.id,
                tx_type,
                amount: r.amount,
                balance_after: r.balance_after,
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;

    let computed = compute_savings_running_balances(&entries)?;
    for change in computed.changed_updates {
        sqlx::query(
            "UPDATE student_savings_transactions \
             SET balance_after = $2, updated_at = NOW() WHERE id = $1",
        )
        .bind(change.id)
        .bind(change.balance_after)
        .execute(&mut **tx)
        .await?;
    }

    sqlx::query(
        "UPDATE student_savings_accounts \
         SET current_balance = $2, updated_at = NOW() WHERE id = $1",
    )
    .bind(savings_account_id)
    .bind(computed.final_balance)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn load_tx_by_id_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<SavingsTransactionRow, AppError> {
    let sql = format!("SELECT {TX_COLS} FROM student_savings_transactions WHERE id = $1");
    let row: SavingsTransactionDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_one(&mut **tx)
        .await?;
    SavingsTransactionRow::try_from(row)
}
