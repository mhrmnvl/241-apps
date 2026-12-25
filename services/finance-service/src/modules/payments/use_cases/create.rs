use std::collections::HashMap;

use platform_core::error::AppError;
use serde_json::json;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::write_payment_audit;
use crate::modules::bills::{apply_paid_amounts_tx, lock_bills_for_update_tx};
use crate::modules::cash_accounts::find_cash_account_by_id_tx;
use crate::modules::ledger::{BalanceCheckMode, PostJournalInput, post_journal_tx};
use crate::modules::payments::domain::{
    CreatePaymentInTxInput, PaymentAllocationInput, PaymentRow, build_bill_payment_journal_lines,
    validate_allocation_inputs, validate_create_payment, validate_optional_note,
};
use crate::modules::payments::dto::{CreatePaymentRequest, StudentPaymentDto};
use crate::modules::payments::repo::{
    CreatePaymentAllocationRepoInput, CreatePaymentRepoInput, writer,
};
use crate::shared::enums::{DocPrefix, JournalSourceType};
use crate::state::FinanceState;

pub(in crate::modules::payments) async fn execute(
    state: &FinanceState,
    req: CreatePaymentRequest,
    actor_id: Uuid,
) -> Result<StudentPaymentDto, AppError> {
    let input = CreatePaymentInTxInput {
        payer_user_id: req.payer_user_id,
        payment_date: req.payment_date,
        cash_account_id: req.cash_account_id,
        payment_method: req.payment_method,
        allocations: req
            .allocations
            .into_iter()
            .map(|a| PaymentAllocationInput {
                bill_id: a.bill_id,
                bill_item_id: a.bill_item_id,
                amount: a.amount,
            })
            .collect(),
        proof_file_id: None,
        note: req.note,
        actor_id,
    };
    validate_allocation_inputs(&input.allocations)?;
    let _ = validate_optional_note(input.note.as_deref())?;

    let mut tx = state.pool.begin().await?;
    let created = create_payment_in_tx(&mut tx, input).await?;
    tx.commit().await?;

    write_payment_audit(
        state,
        actor_id,
        "finance-payments.create",
        created.id,
        json!({
            "receiptNumber": created.receipt_number,
            "payerUserId": created.payer_user_id,
            "paymentDate": created.payment_date.to_string(),
            "paymentMethod": created.payment_method,
            "totalAmount": created.total_amount,
            "journalEntryId": created.journal_entry_id,
        }),
    )
    .await;

    Ok(StudentPaymentDto::from(created))
}

pub async fn create_payment_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: CreatePaymentInTxInput,
) -> Result<PaymentRow, AppError> {
    validate_allocation_inputs(&input.allocations)?;
    let note = validate_optional_note(input.note.as_deref())?;

    let bill_ids: Vec<Uuid> = input.allocations.iter().map(|a| a.bill_id).collect();
    let locked_bills = lock_bills_for_update_tx(tx, &bill_ids).await?;
    let cash_account = find_cash_account_by_id_tx(&mut **tx, input.cash_account_id).await?;
    let bills_by_id: HashMap<Uuid, _> = locked_bills.into_iter().map(|b| (b.id, b)).collect();

    let validated = validate_create_payment(
        input.payer_user_id,
        cash_account,
        &input.allocations,
        &bills_by_id,
    )?;

    let payment_id = Uuid::new_v4();
    let journal = post_journal_tx(
        tx,
        PostJournalInput {
            entry_date: input.payment_date,
            description: format!("Pembayaran tagihan ({})", validated.payer_name_snapshot),
            source_type: JournalSourceType::BillPayment,
            source_id: Some(payment_id),
            source_ref: None,
            created_by_id: input.actor_id,
            entry_number: None,
            doc_prefix: Some(DocPrefix::Kwt),
            lines: build_bill_payment_journal_lines(
                validated.cash_account.coa_account_id,
                &validated.resolved_allocations,
            ),
            check_balances: BalanceCheckMode::None,
        },
    )
    .await?;

    apply_paid_amounts_tx(tx, &validated.bill_updates).await?;

    let repo_input = build_create_repo_input(payment_id, &input, validated, journal, note);
    writer::insert_payment_tx(tx, &repo_input).await
}

fn build_create_repo_input(
    payment_id: Uuid,
    input: &CreatePaymentInTxInput,
    validated: crate::modules::payments::domain::ValidatedPaymentCreation,
    journal: crate::modules::ledger::PostedJournal,
    note: Option<String>,
) -> CreatePaymentRepoInput {
    CreatePaymentRepoInput {
        id: payment_id,
        receipt_number: journal.entry_number,
        payment_date: input.payment_date,
        payer_user_id: input.payer_user_id,
        cash_account_id: validated.cash_account.id,
        payment_method: input.payment_method,
        total_amount: validated.total_amount,
        proof_file_id: input.proof_file_id,
        note,
        received_by_id: input.actor_id,
        journal_entry_id: journal.id,
        allocations: validated
            .resolved_allocations
            .into_iter()
            .map(|alloc| CreatePaymentAllocationRepoInput {
                id: Uuid::new_v4(),
                bill_id: alloc.bill.id,
                bill_item_id: alloc.item.id,
                amount: alloc.amount,
            })
            .collect(),
    }
}
