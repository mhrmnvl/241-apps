use jiff::civil::Date;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::write_savings_audit;
use crate::modules::ledger::{ReverseJournalInput, reverse_journal_tx};
use crate::modules::savings::domain::{
    SavingsTransactionRow, assert_not_in_locked_deposit, assert_savings_tx_voidable,
    validate_void_reason,
};
use crate::modules::savings::dto::{StudentSavingsTransactionDto, VoidSavingsTransactionRequest};
use crate::modules::savings::repo::{tx_reader, writer};
use crate::shared::enums::SavingsTxType;
use crate::state::FinanceState;

pub(in crate::modules::savings) async fn execute(
    state: &FinanceState,
    id: Uuid,
    req: VoidSavingsTransactionRequest,
    actor_id: Uuid,
) -> Result<StudentSavingsTransactionDto, AppError> {
    let void_reason = validate_void_reason(&req.void_reason)?;
    let voided = execute_void_tx(state, id, &void_reason, req.reversal_date, actor_id).await?;

    write_savings_audit(
        state,
        actor_id,
        "finance-savings.void",
        voided.id,
        json!({
            "slipNumber": voided.slip_number,
            "journalEntryId": voided.journal_entry_id,
            "transactionDate": voided.transaction_date.to_string(),
            "voidReason": void_reason,
        }),
    )
    .await;

    Ok(StudentSavingsTransactionDto::from(voided))
}

async fn execute_void_tx(
    state: &FinanceState,
    id: Uuid,
    void_reason: &str,
    reversal_date: Option<Date>,
    actor_id: Uuid,
) -> Result<SavingsTransactionRow, AppError> {
    let mut tx = state.pool.begin().await?;
    let (account, tx_row) = tx_reader::find_account_and_tx_for_update_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("SAVINGS_TX_NOT_FOUND"))?;
    assert_savings_tx_voidable(&tx_row, &account)?;

    let active_deposit = tx_reader::find_active_deposit_for_savings_tx(&mut tx, tx_row.id).await?;
    assert_not_in_locked_deposit(active_deposit.as_ref())?;

    let is_deposit_like = matches!(
        tx_row.tx_type,
        SavingsTxType::Deposit | SavingsTxType::OpeningBalance
    );
    reverse_journal_tx(
        &mut tx,
        ReverseJournalInput {
            journal_entry_id: tx_row.journal_entry_id,
            reversed_by: actor_id,
            reversal_date,
            description: Some(void_reason.to_owned()),
            check_balances: is_deposit_like,
        },
    )
    .await?;

    let voided = writer::mark_voided_and_recalculate_tx(
        &mut tx,
        tx_row.id,
        account.id,
        void_reason,
        actor_id,
    )
    .await?;
    tx.commit().await?;
    Ok(voided)
}
