use std::collections::HashMap;
use std::hash::BuildHasher;

use chrono::NaiveDate;
use uuid::Uuid;

use super::stage2_types::{
    ArrearsPayerItem, ArrearsReport, ArrearsReportTotals, PayerDirectoryEntry,
};
use crate::modules::bills::{BillRow, compute_bill_item_remaining, compute_bill_remaining};
use crate::platform::student_lookup::StudentStatusFilter;
use crate::shared::enums::{BillStatus, PayerKind};

fn fallback_payer_entry(bill: &BillRow) -> PayerDirectoryEntry {
    PayerDirectoryEntry {
        user_id: bill.payer_user_id,
        payer_kind: bill.payer_kind,
        name: bill.payer_name_snapshot.clone(),
        nis: (bill.payer_kind == PayerKind::Student).then(|| bill.payer_code_snapshot.clone()),
        registration_number: (bill.payer_kind == PayerKind::Applicant)
            .then(|| bill.payer_code_snapshot.clone()),
        payer_code: bill.payer_code_snapshot.clone(),
        grade_name: None,
        wave_name: None,
        student_id: bill.student_id,
        admission_application_id: bill.admission_application_id,
        student_status: None,
    }
}

pub(super) fn effective_bill_remaining(bill: &BillRow, fund_id: Option<Uuid>) -> i64 {
    if bill.status == BillStatus::Voided {
        return 0;
    }
    match fund_id {
        Some(target_fund) => bill
            .items
            .iter()
            .filter(|item| !item.is_voided && item.fund_id == target_fund)
            .fold(0_i64, |acc, item| {
                acc.saturating_add(compute_bill_item_remaining(item))
            }),
        None => compute_bill_remaining(bill),
    }
}

#[must_use]
pub fn build_arrears_report<S: BuildHasher>(
    as_of_date: NaiveDate,
    bills: &[BillRow],
    directory: &HashMap<Uuid, PayerDirectoryEntry, S>,
    fund_id: Option<Uuid>,
    overdue_only: bool,
    student_status: Option<StudentStatusFilter>,
) -> ArrearsReport {
    let mut by_payer: HashMap<Uuid, ArrearsPayerItem> = HashMap::new();
    for bill in bills {
        ingest_arrears_bill(
            &mut by_payer,
            bill,
            as_of_date,
            directory,
            fund_id,
            overdue_only,
            student_status,
        );
    }
    let mut items: Vec<ArrearsPayerItem> = by_payer.into_values().collect();
    items.sort_by(|left, right| {
        right
            .overdue_amount
            .cmp(&left.overdue_amount)
            .then_with(|| right.total_remaining.cmp(&left.total_remaining))
            .then_with(|| left.payer_name.cmp(&right.payer_name))
            .then_with(|| left.payer_user_id.cmp(&right.payer_user_id))
    });
    let totals = sum_arrears_totals(&items);
    ArrearsReport {
        as_of_date,
        items,
        totals,
    }
}

fn ingest_arrears_bill<S: BuildHasher>(
    by_payer: &mut HashMap<Uuid, ArrearsPayerItem>,
    bill: &BillRow,
    as_of_date: NaiveDate,
    directory: &HashMap<Uuid, PayerDirectoryEntry, S>,
    fund_id: Option<Uuid>,
    overdue_only: bool,
    student_status: Option<StudentStatusFilter>,
) {
    let remaining = effective_bill_remaining(bill, fund_id);
    if remaining <= 0 {
        return;
    }
    let is_overdue = bill.due_date.is_some_and(|due| due < as_of_date);
    if overdue_only && !is_overdue {
        return;
    }
    let entry = directory
        .get(&bill.payer_user_id)
        .cloned()
        .unwrap_or_else(|| fallback_payer_entry(bill));
    if student_status.is_some_and(|st| entry.student_status != Some(st)) {
        return;
    }
    let item = by_payer
        .entry(bill.payer_user_id)
        .or_insert_with(|| ArrearsPayerItem {
            payer_user_id: bill.payer_user_id,
            payer_kind: entry.payer_kind,
            payer_name: entry.name,
            nis: entry.nis,
            registration_number: entry.registration_number,
            payer_code: entry.payer_code,
            grade_name: entry.grade_name,
            wave_name: entry.wave_name,
            student_status: entry.student_status,
            open_bill_count: 0,
            running_installment_remaining: 0,
            overdue_amount: 0,
            total_remaining: 0,
        });
    item.open_bill_count += 1;
    if is_overdue {
        item.overdue_amount = item.overdue_amount.saturating_add(remaining);
    } else {
        item.running_installment_remaining =
            item.running_installment_remaining.saturating_add(remaining);
    }
    item.total_remaining = item.total_remaining.saturating_add(remaining);
}

fn sum_arrears_totals(items: &[ArrearsPayerItem]) -> ArrearsReportTotals {
    ArrearsReportTotals {
        payer_count: items.len(),
        open_bill_count: items.iter().map(|i| i.open_bill_count).sum(),
        running_installment_remaining: items.iter().fold(0_i64, |a, i| {
            a.saturating_add(i.running_installment_remaining)
        }),
        overdue_amount: items
            .iter()
            .fold(0_i64, |a, i| a.saturating_add(i.overdue_amount)),
        total_remaining: items
            .iter()
            .fold(0_i64, |a, i| a.saturating_add(i.total_remaining)),
    }
}
