use jiff::civil::Date;
use uuid::Uuid;

use super::arrears::effective_bill_remaining;
use super::stage2_types::{
    PayerDirectoryEntry, StudentBillsPaymentsSummary, StudentBillsReport,
    StudentBillsReportSummary, StudentLedgerBillItem,
};
use crate::modules::bills::{BillRow, bill_schedule_status};
use crate::modules::payments::PaymentRow;
use crate::shared::enums::{BillScheduleStatus, BillStatus, PaymentStatus};

#[must_use]
pub(crate) fn build_student_bills_report(
    as_of_date: Date,
    payer_info: PayerDirectoryEntry,
    bills: Vec<BillRow>,
    payments: Vec<PaymentRow>,
    fund_id: Option<Uuid>,
) -> StudentBillsReport {
    let mut summary = StudentBillsReportSummary {
        total_billed: 0,
        total_waived: 0,
        total_written_off: 0,
        total_paid: 0,
        running_installment_remaining: 0,
        overdue_amount: 0,
        total_remaining: 0,
        bill_count: 0,
    };
    let ledger_bills: Vec<StudentLedgerBillItem> = bills
        .into_iter()
        .map(|bill| accumulate_student_bill(bill, as_of_date, fund_id, &mut summary))
        .collect();
    summary.total_remaining = summary
        .running_installment_remaining
        .saturating_add(summary.overdue_amount);

    let total_posted_amount = payments
        .iter()
        .filter(|p| p.status == PaymentStatus::Posted)
        .fold(0_i64, |acc, p| acc.saturating_add(p.total_amount));
    let posted_count = payments
        .iter()
        .filter(|p| p.status == PaymentStatus::Posted)
        .count();
    let voided_count = payments
        .iter()
        .filter(|p| p.status == PaymentStatus::Voided)
        .count();

    StudentBillsReport {
        as_of_date,
        payer_info,
        summary,
        bills: ledger_bills,
        payments_summary: StudentBillsPaymentsSummary {
            total_posted_amount,
            posted_count,
            voided_count,
            payments,
        },
    }
}

fn accumulate_student_bill(
    bill: BillRow,
    as_of_date: Date,
    fund_id: Option<Uuid>,
    summary: &mut StudentBillsReportSummary,
) -> StudentLedgerBillItem {
    let remaining_amount = effective_bill_remaining(&bill, fund_id);
    let is_overdue = bill_schedule_status(remaining_amount, bill.due_date, as_of_date)
        == BillScheduleStatus::Overdue;
    if bill.status != BillStatus::Voided {
        summary.bill_count += 1;
        add_bill_amounts(&bill, fund_id, summary);
        if remaining_amount > 0 {
            if is_overdue {
                summary.overdue_amount = summary.overdue_amount.saturating_add(remaining_amount);
            } else {
                summary.running_installment_remaining = summary
                    .running_installment_remaining
                    .saturating_add(remaining_amount);
            }
        }
    }
    StudentLedgerBillItem {
        bill,
        remaining_amount,
        is_overdue,
    }
}

fn add_bill_amounts(
    bill: &BillRow,
    fund_id: Option<Uuid>,
    summary: &mut StudentBillsReportSummary,
) {
    if let Some(target_fund) = fund_id {
        for item in bill
            .items
            .iter()
            .filter(|i| !i.is_voided && i.fund_id == target_fund)
        {
            summary.total_billed = summary.total_billed.saturating_add(item.amount);
            summary.total_waived = summary.total_waived.saturating_add(item.waived_amount);
            summary.total_written_off = summary
                .total_written_off
                .saturating_add(item.written_off_amount);
            summary.total_paid = summary.total_paid.saturating_add(item.paid_amount);
        }
    } else {
        summary.total_billed = summary.total_billed.saturating_add(bill.total_amount);
        summary.total_waived = summary.total_waived.saturating_add(bill.waived_amount);
        summary.total_written_off = summary
            .total_written_off
            .saturating_add(bill.written_off_amount);
        summary.total_paid = summary.total_paid.saturating_add(bill.paid_amount);
    }
}
