use jiff::civil::Date;
use platform_core::error::AppError;
use uuid::Uuid;

use super::{BillItemRow, BillRow};
use crate::modules::fee_configs::ConcessionRow;
use crate::shared::enums::{BillScheduleStatus, BillStatus};
use crate::shared::money::assert_positive_rupiah;

#[must_use]
pub fn select_active_concession_for_date(
    concessions: &[ConcessionRow],
    user_id: Uuid,
    fee_type_id: Uuid,
    issue_date: Date,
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
pub fn bill_schedule_status(
    remaining_amount: i64,
    due_date: Option<Date>,
    today: Date,
) -> BillScheduleStatus {
    if remaining_amount <= 0 {
        BillScheduleStatus::Settled
    } else if due_date.is_some_and(|due| due < today) {
        BillScheduleStatus::Overdue
    } else {
        BillScheduleStatus::Running
    }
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
        return Err(AppError::conflict("BILL_ALREADY_VOIDED"));
    }
    let item = bill
        .items
        .iter()
        .find(|candidate| candidate.id == item_id)
        .ok_or_else(|| AppError::not_found("BILL_ITEM_NOT_FOUND"))?;
    if item.is_voided {
        return Err(AppError::conflict("BILL_ITEM_ALREADY_VOIDED"));
    }
    let remaining = compute_bill_item_remaining(item);
    if amount > remaining {
        return Err(AppError::conflict("ADJUSTMENT_EXCEEDS_REMAINING"));
    }
    Ok(item)
}

pub fn assert_bill_voidable(bill: &BillRow) -> Result<(), AppError> {
    if bill.status == BillStatus::Voided {
        return Err(AppError::conflict("BILL_ALREADY_VOIDED"));
    }
    if bill.paid_amount > 0 {
        return Err(AppError::conflict("BILL_HAS_PAYMENTS"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    #[test]
    fn a_bill_is_overdue_only_after_its_due_date_and_while_money_is_open() {
        let today = date(2026, 12, 25);
        for (remaining, due, expected) in [
            (0, Some(date(2026, 12, 1)), BillScheduleStatus::Settled),
            (1, Some(date(2026, 12, 24)), BillScheduleStatus::Overdue),
            (1, Some(today), BillScheduleStatus::Running),
            (1, None, BillScheduleStatus::Running),
        ] {
            assert_eq!(bill_schedule_status(remaining, due, today), expected);
        }
    }
}
