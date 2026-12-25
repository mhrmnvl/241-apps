use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::write_tx_audit;
use crate::modules::cash_transactions::domain::{
    assert_not_in_locked_deposit, assert_voidable_status, normalize_reason,
};
use crate::modules::cash_transactions::dto::{CashTransactionDto, VoidCashTransactionRequest};
use crate::modules::cash_transactions::repo::reader::{
    find_active_deposit_for_cash_tx, find_by_id_for_update_tx,
};
use crate::modules::cash_transactions::repo::writer::void_tx;
use crate::modules::ledger::{ReverseJournalInput, reverse_journal_tx};
use crate::state::FinanceState;

pub(in crate::modules::cash_transactions) async fn execute(
    state: &FinanceState,
    id: Uuid,
    req: VoidCashTransactionRequest,
    actor_id: Uuid,
) -> Result<CashTransactionDto, AppError> {
    let void_reason = normalize_reason(&req.void_reason, "cancelReason")?;

    let mut tx = state.pool.begin().await?;
    let existing = find_by_id_for_update_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("CASH_TRANSACTION_NOT_FOUND"))?;
    let journal_entry_id = assert_voidable_status(existing.status, existing.journal_entry_id)?;

    let active_deposit = find_active_deposit_for_cash_tx(&mut tx, existing.id).await?;
    assert_not_in_locked_deposit(active_deposit.as_ref())?;

    reverse_journal_tx(
        &mut tx,
        ReverseJournalInput {
            journal_entry_id,
            reversed_by: actor_id,
            reversal_date: req.reversal_date,
            description: Some(void_reason.clone()),
            check_balances: true,
        },
    )
    .await?;

    let voided = void_tx(&mut tx, existing.id, &void_reason, actor_id).await?;
    tx.commit().await?;

    write_tx_audit(
        state,
        actor_id,
        "finance-transactions.void",
        voided.id,
        json!({
            "documentNumber": voided.document_number,
            "journalEntryId": voided.journal_entry_id,
            "transactionDate": voided.transaction_date.to_string(),
            "voidReason": void_reason,
        }),
    )
    .await;

    Ok(CashTransactionDto::from(voided))
}
