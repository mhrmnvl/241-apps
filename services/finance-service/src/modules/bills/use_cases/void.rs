use std::collections::HashSet;

use chrono::NaiveDate;
use platform_core::error::AppError;
use serde_json::json;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::write_bill_audit;
use crate::modules::bills::domain::{
    BillRow, MAX_VOID_REASON_LEN, assert_bill_voidable, validate_required_reason,
};
use crate::modules::bills::dto::{StudentBillDto, VoidBillRequest};
use crate::modules::bills::repo::reader::find_by_id_for_update_tx;
use crate::modules::bills::repo::writer::mark_voided_tx;
use crate::modules::ledger::{ReverseJournalInput, reverse_journal_tx};
use crate::state::FinanceState;

pub(in crate::modules::bills) async fn execute(
    state: &FinanceState,
    id: Uuid,
    req: VoidBillRequest,
    actor_id: Uuid,
) -> Result<StudentBillDto, AppError> {
    let void_reason =
        validate_required_reason(&req.void_reason, "Alasan pembatalan", MAX_VOID_REASON_LEN)?;

    let mut tx = state.pool.begin().await?;
    let bill = find_by_id_for_update_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Tagihan tidak ditemukan"))?;
    assert_bill_voidable(&bill)?;
    reverse_bill_journals_tx(&mut tx, &bill, req.reversal_date, &void_reason, actor_id).await?;
    let voided = mark_voided_tx(&mut tx, bill.id, &void_reason).await?;
    tx.commit().await?;

    write_bill_audit(
        state,
        actor_id,
        "finance-bills.void",
        Some(voided.id),
        json!({
            "billNumber": voided.bill_number,
            "issueJournalEntryId": voided.issue_journal_entry_id,
            "voidReason": void_reason,
        }),
    )
    .await;

    Ok(StudentBillDto::from(voided))
}

async fn reverse_bill_journals_tx(
    tx: &mut Transaction<'_, Postgres>,
    bill: &BillRow,
    reversal_date: Option<NaiveDate>,
    void_reason: &str,
    actor_id: Uuid,
) -> Result<(), AppError> {
    let mut seen_journals = HashSet::new();
    for adj in &bill.adjustments {
        if seen_journals.insert(adj.journal_entry_id) {
            reverse_journal_tx(
                tx,
                ReverseJournalInput {
                    journal_entry_id: adj.journal_entry_id,
                    reversed_by: actor_id,
                    reversal_date,
                    description: Some(void_reason.to_owned()),
                    check_balances: false,
                },
            )
            .await?;
        }
    }
    if let Some(issue_journal_id) = bill.issue_journal_entry_id {
        reverse_journal_tx(
            tx,
            ReverseJournalInput {
                journal_entry_id: issue_journal_id,
                reversed_by: actor_id,
                reversal_date,
                description: Some(void_reason.to_owned()),
                check_balances: false,
            },
        )
        .await?;
    }
    Ok(())
}
