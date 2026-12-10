use std::collections::{BTreeMap, HashMap};
use std::hash::BuildHasher;

use platform_core::error::AppError;
use uuid::Uuid;

use super::{ActiveDepositRef, PaymentAllocationRow, PaymentRow};
use crate::modules::bills::{BillItemPaidUpdate, BillPaidUpdate, BillRow, compute_bill_status};
use crate::shared::enums::{CashierDepositStatus, PaymentStatus};

pub fn assert_proof_attachable_status(status: PaymentStatus) -> Result<(), AppError> {
    if status == PaymentStatus::Voided {
        return Err(AppError::conflict(
            "PAYMENT_ALREADY_VOIDED",
            "Tidak dapat melampirkan bukti pada pembayaran yang sudah dibatalkan",
        ));
    }
    Ok(())
}

pub fn assert_payment_voidable(payment: &PaymentRow) -> Result<(), AppError> {
    if payment.status == PaymentStatus::Voided {
        return Err(AppError::conflict(
            "PAYMENT_ALREADY_VOIDED",
            "Pembayaran sudah dibatalkan",
        ));
    }
    Ok(())
}

pub fn assert_not_in_locked_deposit(active: Option<&ActiveDepositRef>) -> Result<(), AppError> {
    if let Some(deposit) = active
        && matches!(
            deposit.status,
            CashierDepositStatus::Submitted | CashierDepositStatus::Received
        )
    {
        return Err(AppError::Conflict {
            code: None,
            message: format!(
                "Pembayaran sudah masuk setoran {} ({}) dan tidak dapat dibatalkan",
                deposit.deposit_number, deposit.status
            ),
        });
    }
    Ok(())
}

pub fn build_void_payment_bill_updates<S: BuildHasher>(
    bills_by_id: &HashMap<Uuid, BillRow, S>,
    allocations: &[PaymentAllocationRow],
) -> Result<Vec<BillPaidUpdate>, AppError> {
    let mut deltas: BTreeMap<Uuid, (&BillRow, i64, Vec<BillItemPaidUpdate>)> = BTreeMap::new();
    for alloc in allocations {
        let (bill, item_id, new_item_paid) = compute_item_void_paid(bills_by_id, alloc)?;
        let entry = deltas.entry(bill.id).or_insert((bill, 0, Vec::new()));
        entry.1 += alloc.amount;
        entry.2.push(BillItemPaidUpdate {
            bill_item_id: item_id,
            new_paid_amount: new_item_paid,
        });
    }
    deltas
        .into_values()
        .map(|(bill, delta, items)| build_single_bill_void_update(bill, delta, items))
        .collect()
}

fn compute_item_void_paid<'a, S: BuildHasher>(
    bills_by_id: &'a HashMap<Uuid, BillRow, S>,
    alloc: &PaymentAllocationRow,
) -> Result<(&'a BillRow, Uuid, i64), AppError> {
    let bill = bills_by_id
        .get(&alloc.bill_id)
        .ok_or_else(|| AppError::not_found("Tagihan terkait tidak ditemukan"))?;
    let item = bill
        .items
        .iter()
        .find(|candidate| candidate.id == alloc.bill_item_id)
        .ok_or_else(|| AppError::not_found("Item tagihan terkait tidak ditemukan"))?;
    let new_item_paid = item.paid_amount - alloc.amount;
    if new_item_paid < 0 {
        return Err(AppError::Conflict {
            code: None,
            message: "Nominal terbayar item tagihan tidak boleh menjadi negatif".to_owned(),
        });
    }
    Ok((bill, item.id, new_item_paid))
}

fn build_single_bill_void_update(
    bill: &BillRow,
    delta: i64,
    items: Vec<BillItemPaidUpdate>,
) -> Result<BillPaidUpdate, AppError> {
    let new_paid = bill.paid_amount - delta;
    if new_paid < 0 {
        return Err(AppError::Conflict {
            code: None,
            message: "Nominal terbayar tagihan tidak boleh menjadi negatif".to_owned(),
        });
    }
    let new_status = compute_bill_status(
        bill.status,
        bill.total_amount,
        bill.waived_amount,
        bill.written_off_amount,
        new_paid,
    );
    Ok(BillPaidUpdate {
        bill_id: bill.id,
        new_paid_amount: new_paid,
        new_status,
        items,
    })
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn deposit_lock_blocks_submitted_and_received_but_allows_draft_and_rejected() -> TestResult {
        assert!(assert_not_in_locked_deposit(None).is_ok());
        let draft = ActiveDepositRef {
            deposit_number: "STR-202612-0001".to_owned(),
            status: CashierDepositStatus::Draft,
        };
        assert!(assert_not_in_locked_deposit(Some(&draft)).is_ok());
        let rejected = ActiveDepositRef {
            deposit_number: "STR-202612-0002".to_owned(),
            status: CashierDepositStatus::Rejected,
        };
        assert!(assert_not_in_locked_deposit(Some(&rejected)).is_ok());
        for status in [
            CashierDepositStatus::Submitted,
            CashierDepositStatus::Received,
        ] {
            let locked = ActiveDepositRef {
                deposit_number: "STR-202612-0003".to_owned(),
                status,
            };
            let err = assert_not_in_locked_deposit(Some(&locked))
                .err()
                .ok_or("expected locked deposit conflict")?;
            assert_eq!(err.status_code(), StatusCode::CONFLICT);
        }
        Ok(())
    }

    #[test]
    fn proof_attachment_blocks_voided_payment() -> TestResult {
        assert!(assert_proof_attachable_status(PaymentStatus::Posted).is_ok());
        let err = assert_proof_attachable_status(PaymentStatus::Voided)
            .err()
            .ok_or("expected voided conflict")?;
        assert_eq!(err.status_code(), StatusCode::CONFLICT);
        Ok(())
    }
}
