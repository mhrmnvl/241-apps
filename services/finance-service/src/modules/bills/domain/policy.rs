use chrono::NaiveDate;
use platform_core::error::AppError;
use uuid::Uuid;

use super::{BillItemRow, BillRow};
use crate::modules::fee_configs::ConcessionRow;
use crate::shared::enums::BillStatus;
use crate::shared::money::assert_positive_rupiah;

#[must_use]
pub fn select_active_concession_for_date(
    concessions: &[ConcessionRow],
    user_id: Uuid,
    fee_type_id: Uuid,
    issue_date: NaiveDate,
) -> Option<&ConcessionRow> {
    concessions.iter().find(|c| {
        c.is_active
            && c.user_id == user_id
            && c.fee_type_id == fee_type_id
            && c.effective_from <= issue_date
            && c.effective_to.is_none_or(|to| to >= issue_date)
    })
}

#[must_use]
pub const fn compute_bill_item_remaining(item: &BillItemRow) -> i64 {
    if item.is_voided {
        return 0;
    }
    item.amount - item.waived_amount - item.written_off_amount - item.paid_amount
}

#[must_use]
pub const fn compute_bill_remaining(bill: &BillRow) -> i64 {
    if matches!(bill.status, BillStatus::Voided) {
        return 0;
    }
    bill.total_amount - bill.waived_amount - bill.written_off_amount - bill.paid_amount
}

#[must_use]
pub const fn compute_bill_status(
    current_status: BillStatus,
    total_amount: i64,
    waived_amount: i64,
    written_off_amount: i64,
    paid_amount: i64,
) -> BillStatus {
    if matches!(current_status, BillStatus::Voided) {
        return BillStatus::Voided;
    }
    let remaining = total_amount - waived_amount - written_off_amount - paid_amount;
    if remaining <= 0 {
        if written_off_amount > 0 {
            return BillStatus::WrittenOff;
        }
        if paid_amount > 0 {
            return BillStatus::Paid;
        }
        return BillStatus::Waived;
    }
    if paid_amount > 0 {
        BillStatus::Partial
    } else {
        BillStatus::Open
    }
}

pub fn assert_bill_adjustable(
    bill: &BillRow,
    item_id: Uuid,
    amount: i64,
) -> Result<&BillItemRow, AppError> {
    assert_positive_rupiah(amount, "amount")?;
    if bill.status == BillStatus::Voided {
        return Err(AppError::conflict(
            "BILL_ALREADY_VOIDED",
            "Tidak dapat menyesuaikan tagihan yang sudah dibatalkan",
        ));
    }
    let item = bill
        .items
        .iter()
        .find(|candidate| candidate.id == item_id)
        .ok_or_else(|| AppError::not_found("Item tagihan tidak ditemukan pada tagihan ini"))?;
    if item.is_voided {
        return Err(AppError::conflict(
            "BILL_ALREADY_VOIDED",
            "Tidak dapat menyesuaikan item tagihan yang sudah dibatalkan",
        ));
    }
    let remaining = compute_bill_item_remaining(item);
    if amount > remaining {
        return Err(AppError::Conflict {
            code: None,
            message: "Nominal penyesuaian melebihi sisa tagihan item".to_owned(),
        });
    }
    Ok(item)
}

pub fn assert_bill_voidable(bill: &BillRow) -> Result<(), AppError> {
    if bill.status == BillStatus::Voided {
        return Err(AppError::conflict(
            "BILL_ALREADY_VOIDED",
            "Tagihan sudah dibatalkan sebelumnya",
        ));
    }
    if bill.paid_amount > 0 {
        return Err(AppError::conflict(
            "BILL_HAS_PAYMENTS",
            "Tagihan yang sudah memiliki pembayaran tidak dapat dibatalkan",
        ));
    }
    Ok(())
}
