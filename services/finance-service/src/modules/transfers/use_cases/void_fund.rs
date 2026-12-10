use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::write_transfer_audit;
use crate::modules::ledger::{ReverseJournalInput, reverse_journal_tx};
use crate::modules::transfers::domain::{assert_posted_transfer_voidable, normalize_void_reason};
use crate::modules::transfers::dto::{FundTransferDto, VoidTransferRequest};
use crate::modules::transfers::repo::fund_repo::{find_by_id_for_update_tx, mark_voided_tx};
use crate::state::FinanceState;

pub(in crate::modules::transfers) async fn execute(
    state: &FinanceState,
    id: Uuid,
    req: VoidTransferRequest,
    actor_id: Uuid,
) -> Result<FundTransferDto, AppError> {
    let void_reason = normalize_void_reason(&req.void_reason)?;

    let mut tx = state.pool.begin().await?;
    let existing = find_by_id_for_update_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Transfer antar dana tidak ditemukan"))?;
    let journal_entry_id =
        assert_posted_transfer_voidable(existing.status, existing.journal_entry_id)?;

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

    let voided = mark_voided_tx(&mut tx, existing.id, &void_reason).await?;
    tx.commit().await?;

    write_transfer_audit(
        state,
        actor_id,
        "finance-fund-transfers.manage",
        "finance-fund-transfers",
        voided.id,
        json!({
            "documentNumber": voided.document_number,
            "transferDate": voided.transfer_date.to_string(),
            "voidReason": void_reason,
        }),
    )
    .await;

    Ok(FundTransferDto::from(voided))
}
