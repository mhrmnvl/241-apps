use platform_core::error::AppError;
use uuid::Uuid;

use super::{LoadRefsParams, load_and_validate_refs_tx};
use crate::modules::cash_transactions::domain::{apply_counterparty_patch, assert_editable_status};
use crate::modules::cash_transactions::dto::{CashTransactionDto, UpdateCashTransactionRequest};
use crate::modules::cash_transactions::repo::reader::find_by_id_for_update_tx;
use crate::modules::cash_transactions::repo::writer::{UpdateCashTxParams, update_tx};
use crate::modules::ledger::assert_open_period_tx;
use crate::state::FinanceState;

pub(in crate::modules::cash_transactions) async fn execute(
    state: &FinanceState,
    id: Uuid,
    req: UpdateCashTransactionRequest,
) -> Result<CashTransactionDto, AppError> {
    let mut tx = state.pool.begin().await?;
    let existing = find_by_id_for_update_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Transaksi kas tidak ditemukan"))?;
    assert_editable_status(existing.status)?;

    let next_date = req.transaction_date.unwrap_or(existing.transaction_date);
    let next_cash_account_id = req.cash_account_id.unwrap_or(existing.cash_account_id);
    let next_fund_id = req.fund_id.unwrap_or(existing.fund_id);
    let next_category_id = req.category_id.unwrap_or(existing.category_id);
    let next_amount = req.amount.unwrap_or(existing.amount);
    let next_description = req.description.unwrap_or(existing.description);
    let next_counterparty = apply_counterparty_patch(existing.counterparty, req.counterparty)?;

    let refs = load_and_validate_refs_tx(
        &mut tx,
        LoadRefsParams {
            direction: existing.direction,
            cash_account_id: next_cash_account_id,
            fund_id: next_fund_id,
            category_id: next_category_id,
            amount: next_amount,
            description: &next_description,
            counterparty: next_counterparty.as_deref(),
        },
    )
    .await?;

    assert_open_period_tx(&mut tx, next_date).await?;

    let updated = update_tx(
        &mut tx,
        UpdateCashTxParams {
            id: existing.id,
            transaction_date: next_date,
            cash_account_id: refs.cash_account.id,
            fund_id: refs.fund.id,
            category_id: refs.category.id,
            amount: next_amount,
            description: refs.description,
            counterparty: refs.counterparty,
        },
    )
    .await?;
    tx.commit().await?;

    Ok(CashTransactionDto::from(updated))
}
