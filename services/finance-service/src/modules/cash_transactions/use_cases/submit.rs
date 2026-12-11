use jiff::Timestamp;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::{LoadRefsParams, load_and_validate_refs_tx, write_tx_audit};
use crate::modules::cash_transactions::domain::assert_submittable_status;
use crate::modules::cash_transactions::dto::CashTransactionDto;
use crate::modules::cash_transactions::repo::reader::find_by_id_for_update_tx;
use crate::modules::cash_transactions::repo::writer::submit_tx;
use crate::modules::ledger::assert_open_period_tx;
use crate::state::FinanceState;

pub(in crate::modules::cash_transactions) async fn execute(
    state: &FinanceState,
    id: Uuid,
    actor_id: Uuid,
) -> Result<CashTransactionDto, AppError> {
    let mut tx = state.pool.begin().await?;
    let existing = find_by_id_for_update_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Transaksi kas tidak ditemukan"))?;
    assert_submittable_status(existing.direction, existing.status)?;

    load_and_validate_refs_tx(
        &mut tx,
        LoadRefsParams {
            direction: existing.direction,
            cash_account_id: existing.cash_account_id,
            fund_id: existing.fund_id,
            category_id: existing.category_id,
            amount: existing.amount,
            description: &existing.description,
            counterparty: existing.counterparty.as_deref(),
        },
    )
    .await?;

    assert_open_period_tx(&mut tx, existing.transaction_date).await?;

    let submitted = submit_tx(&mut tx, existing.id, Timestamp::now()).await?;
    tx.commit().await?;

    write_tx_audit(
        state,
        actor_id,
        "finance-transactions.submit",
        submitted.id,
        json!({
            "documentNumber": submitted.document_number,
            "transactionDate": submitted.transaction_date.to_string(),
        }),
    )
    .await;

    Ok(CashTransactionDto::from(submitted))
}
