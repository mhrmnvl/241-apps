use std::collections::HashMap;

use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::write_payment_audit;
use crate::modules::bills::{apply_paid_amounts_tx, lock_bills_for_update_tx};
use crate::modules::ledger::{ReverseJournalInput, reverse_journal_tx};
use crate::modules::payments::domain::{
    assert_not_in_locked_deposit, assert_payment_voidable, build_void_payment_bill_updates,
    validate_void_reason,
};
use crate::modules::payments::dto::{StudentPaymentDto, VoidPaymentRequest};
use crate::modules::payments::repo::{reader, writer};
use crate::state::FinanceState;

pub(in crate::modules::payments) async fn execute(
    state: &FinanceState,
    id: Uuid,
    req: VoidPaymentRequest,
    actor_id: Uuid,
) -> Result<StudentPaymentDto, AppError> {
    let void_reason = validate_void_reason(&req.void_reason)?;
    let voided = execute_void_tx(state, id, &void_reason, req.reversal_date, actor_id).await?;

    write_payment_audit(
        state,
        actor_id,
        "finance-payments.void",
        voided.id,
        json!({
            "receiptNumber": voided.receipt_number,
            "journalEntryId": voided.journal_entry_id,
            "paymentDate": voided.payment_date.to_string(),
            "voidReason": void_reason,
        }),
    )
    .await;

    Ok(StudentPaymentDto::from(voided))
}

async fn execute_void_tx(
    state: &FinanceState,
    id: Uuid,
    void_reason: &str,
    reversal_date: Option<jiff::civil::Date>,
    actor_id: Uuid,
) -> Result<crate::modules::payments::domain::PaymentRow, AppError> {
    let mut tx = state.pool.begin().await?;
    let payment = reader::find_by_id_for_update_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("PAYMENT_NOT_FOUND"))?;
    assert_payment_voidable(&payment)?;

    let active_deposit = reader::find_active_deposit_for_payment_tx(&mut tx, payment.id).await?;
    assert_not_in_locked_deposit(active_deposit.as_ref())?;

    let bill_ids: Vec<Uuid> = payment.allocations.iter().map(|a| a.bill_id).collect();
    let locked_bills = lock_bills_for_update_tx(&mut tx, &bill_ids).await?;
    let bills_by_id: HashMap<Uuid, _> = locked_bills.into_iter().map(|b| (b.id, b)).collect();
    let bill_updates = build_void_payment_bill_updates(&bills_by_id, &payment.allocations)?;

    reverse_journal_tx(
        &mut tx,
        ReverseJournalInput {
            journal_entry_id: payment.journal_entry_id,
            reversed_by: actor_id,
            reversal_date,
            description: Some(void_reason.to_owned()),
            check_balances: true,
        },
    )
    .await?;

    apply_paid_amounts_tx(&mut tx, &bill_updates).await?;
    let voided = writer::mark_voided_tx(&mut tx, payment.id, void_reason, actor_id).await?;
    tx.commit().await?;
    Ok(voided)
}
