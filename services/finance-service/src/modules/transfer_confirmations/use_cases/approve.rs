use jiff::Timestamp;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::write_confirmation_audit;
use crate::modules::cash_accounts::find_cash_account_by_id_tx;
use crate::modules::payments::{
    CreatePaymentInTxInput, PaymentAllocationInput, create_payment_in_tx,
};
use crate::modules::transfer_confirmations::domain::{
    TransferConfirmationRow, assert_pending_status, resolve_override_note,
    validate_target_bank_account,
};
use crate::modules::transfer_confirmations::dto::{
    ApproveTransferConfirmationRequest, TransferConfirmationDto,
};
use crate::modules::transfer_confirmations::repo::{reader, writer};
use crate::shared::enums::PaymentMethod;
use crate::state::FinanceState;

pub(in crate::modules::transfer_confirmations) async fn execute(
    state: &FinanceState,
    id: Uuid,
    req: ApproveTransferConfirmationRequest,
    actor_id: Uuid,
) -> Result<TransferConfirmationDto, AppError> {
    let (approved, posted_amount) = approve_in_tx(state, id, req, actor_id).await?;

    write_confirmation_audit(
        state,
        actor_id,
        "finance-transfer-confirmations.approve",
        approved.id,
        json!({
            "confirmationNumber": approved.confirmation_number,
            "studentPaymentId": approved.student_payment_id,
            "studentPaymentReceiptNumber": approved.student_payment_receipt_number,
            "transferDate": approved.transfer_date.to_string(),
            "claimedAmount": approved.amount,
            "postedAmount": posted_amount,
        }),
    )
    .await;

    Ok(TransferConfirmationDto::from(approved))
}

async fn approve_in_tx(
    state: &FinanceState,
    id: Uuid,
    req: ApproveTransferConfirmationRequest,
    actor_id: Uuid,
) -> Result<(TransferConfirmationRow, i64), AppError> {
    let mut tx = state.pool.begin().await?;
    let locked = reader::find_by_id_for_update_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Konfirmasi transfer tidak ditemukan"))?;
    assert_pending_status(locked.status)?;

    let cash_account_id = req.cash_account_id.unwrap_or(locked.target_cash_account_id);
    let cash_account = find_cash_account_by_id_tx(&mut *tx, cash_account_id).await?;
    let bank = validate_target_bank_account(
        cash_account,
        "Rekening bank penerima tidak ditemukan",
        "Konfirmasi transfer hanya dapat diposting ke rekening bank",
    )?;
    let allocations = resolve_allocations(&locked, req.allocations)?;
    let note = resolve_override_note(locked.note.clone(), req.note)?;

    let payment = create_payment_in_tx(
        &mut tx,
        CreatePaymentInTxInput {
            payer_user_id: locked.payer_user_id,
            payment_date: req.payment_date.unwrap_or(locked.transfer_date),
            cash_account_id: bank.id,
            payment_method: PaymentMethod::Transfer,
            allocations,
            proof_file_id: Some(locked.proof_file_id),
            note,
            actor_id,
        },
    )
    .await?;

    let approved =
        writer::mark_approved_tx(&mut tx, locked.id, payment.id, actor_id, Timestamp::now())
            .await?;
    tx.commit().await?;
    Ok((approved, payment.total_amount))
}

fn resolve_allocations(
    locked: &TransferConfirmationRow,
    override_allocs: Option<
        Vec<crate::modules::transfer_confirmations::dto::TransferConfirmationItemInputDto>,
    >,
) -> Result<Vec<PaymentAllocationInput>, AppError> {
    match override_allocs {
        Some(items) if items.is_empty() => Err(AppError::bad_request(
            "Minimal satu alokasi pembayaran wajib diisi",
        )),
        Some(items) => Ok(items
            .into_iter()
            .map(|a| PaymentAllocationInput {
                bill_id: a.bill_id,
                bill_item_id: a.bill_item_id,
                amount: a.amount,
            })
            .collect()),
        None => Ok(locked
            .items
            .iter()
            .map(|i| PaymentAllocationInput {
                bill_id: i.bill_id,
                bill_item_id: i.bill_item_id,
                amount: i.amount,
            })
            .collect()),
    }
}
