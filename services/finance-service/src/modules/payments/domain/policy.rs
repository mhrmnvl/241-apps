use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::BuildHasher;

use platform_core::error::AppError;
use uuid::Uuid;

use super::{
    MAX_NOTE_LEN, MAX_VOID_REASON_LEN, PaymentAllocationInput, ResolvedPaymentAllocation,
    ValidatedPaymentCreation,
};
use crate::modules::bills::{
    BillItemPaidUpdate, BillItemRow, BillPaidUpdate, BillRow, compute_bill_item_remaining,
    compute_bill_status,
};
use crate::modules::cash_accounts::CashAccountRow;
use crate::modules::ledger::PostJournalLineInput;
use crate::shared::enums::BillStatus;
use crate::shared::money::assert_positive_rupiah;

pub fn validate_allocation_inputs(allocations: &[PaymentAllocationInput]) -> Result<(), AppError> {
    if allocations.is_empty() {
        return Err(AppError::bad_request("NO_BILL_ITEM_SELECTED"));
    }
    let mut seen_items = HashSet::with_capacity(allocations.len());
    for alloc in allocations {
        assert_positive_rupiah(alloc.amount, "amount")?;
        if !seen_items.insert(alloc.bill_item_id) {
            return Err(AppError::bad_request("DUPLICATE_BILL_ITEM"));
        }
    }
    Ok(())
}

pub fn validate_optional_note(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_NOTE_LEN {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "notes")
            .with("max", MAX_NOTE_LEN));
    }
    Ok(Some(trimmed.to_owned()))
}

pub fn validate_void_reason(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "cancelReason"));
    }
    if trimmed.chars().count() > MAX_VOID_REASON_LEN {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "cancelReason")
            .with("max", MAX_VOID_REASON_LEN));
    }
    Ok(trimmed.to_owned())
}

pub fn validate_create_payment<S: BuildHasher>(
    payer_user_id: Uuid,
    cash_account: Option<CashAccountRow>,
    allocations: &[PaymentAllocationInput],
    bills_by_id: &HashMap<Uuid, BillRow, S>,
) -> Result<ValidatedPaymentCreation, AppError> {
    validate_allocation_inputs(allocations)?;
    let cash_account = cash_account.ok_or_else(|| AppError::not_found("CASH_ACCOUNT_NOT_FOUND"))?;
    if !cash_account.is_active {
        return Err(AppError::bad_request("CASH_ACCOUNT_INACTIVE"));
    }

    let mut resolved = Vec::with_capacity(allocations.len());
    let mut deltas: BTreeMap<Uuid, (&BillRow, i64, Vec<BillItemPaidUpdate>)> = BTreeMap::new();
    let mut total_amount = 0_i64;

    for alloc in allocations {
        let (bill, item) = resolve_target_bill_item(payer_user_id, alloc, bills_by_id)?;
        total_amount = checked_add_rupiah(total_amount, alloc.amount)?;
        let new_item_paid = checked_add_rupiah(item.paid_amount, alloc.amount)?;
        resolved.push(ResolvedPaymentAllocation {
            bill: bill.clone(),
            item: item.clone(),
            amount: alloc.amount,
        });
        let entry = deltas.entry(bill.id).or_insert((bill, 0, Vec::new()));
        entry.1 = checked_add_rupiah(entry.1, alloc.amount)?;
        entry.2.push(BillItemPaidUpdate {
            bill_item_id: item.id,
            new_paid_amount: new_item_paid,
        });
    }

    let payer_name_snapshot = resolved
        .first()
        .map_or_default(|r| r.bill.payer_name_snapshot.clone());
    let bill_updates = build_create_bill_updates(deltas)?;

    Ok(ValidatedPaymentCreation {
        cash_account,
        payer_name_snapshot,
        total_amount,
        resolved_allocations: resolved,
        bill_updates,
    })
}

fn checked_add_rupiah(lhs: i64, rhs: i64) -> Result<i64, AppError> {
    lhs.checked_add(rhs)
        .ok_or_else(|| AppError::bad_request("AMOUNT_TOO_LARGE"))
}

fn resolve_target_bill_item<'a, S: BuildHasher>(
    payer_user_id: Uuid,
    alloc: &PaymentAllocationInput,
    bills_by_id: &'a HashMap<Uuid, BillRow, S>,
) -> Result<(&'a BillRow, &'a BillItemRow), AppError> {
    let bill = bills_by_id
        .get(&alloc.bill_id)
        .ok_or_else(|| AppError::not_found("BILL_NOT_FOUND"))?;
    if bill.status == BillStatus::Voided {
        return Err(AppError::conflict("BILL_ALREADY_VOIDED"));
    }
    if bill.payer_user_id != payer_user_id {
        return Err(AppError::bad_request("BILLS_FROM_OTHER_PAYER"));
    }
    let item = bill
        .items
        .iter()
        .find(|candidate| candidate.id == alloc.bill_item_id)
        .ok_or_else(|| AppError::not_found("BILL_ITEM_NOT_FOUND"))?;
    if item.is_voided {
        return Err(AppError::conflict("BILL_ITEM_ALREADY_VOIDED"));
    }
    if alloc.amount > compute_bill_item_remaining(item) {
        return Err(
            AppError::conflict("OVERPAYMENT_NOT_ALLOWED").with("billItem", &item.description)
        );
    }
    Ok((bill, item))
}

fn build_create_bill_updates(
    deltas: BTreeMap<Uuid, (&BillRow, i64, Vec<BillItemPaidUpdate>)>,
) -> Result<Vec<BillPaidUpdate>, AppError> {
    deltas
        .into_values()
        .map(|(bill, delta, items)| {
            let new_paid = checked_add_rupiah(bill.paid_amount, delta)?;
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
        })
        .collect()
}

pub fn build_bill_payment_journal_lines(
    cash_coa_account_id: Uuid,
    allocations: &[ResolvedPaymentAllocation],
) -> Vec<PostJournalLineInput> {
    let mut lines = Vec::with_capacity(allocations.len() * 2);
    for alloc in allocations {
        let memo = format!("{} - {}", alloc.bill.bill_number, alloc.item.description);
        lines.push(PostJournalLineInput {
            account_id: cash_coa_account_id,
            fund_id: Some(alloc.item.fund_id),
            category_id: Some(alloc.item.category_id),
            debit: alloc.amount,
            credit: 0,
            memo: Some(memo.clone()),
        });
        lines.push(PostJournalLineInput {
            account_id: alloc.item.receivable_coa_id,
            fund_id: Some(alloc.item.fund_id),
            category_id: None,
            debit: 0,
            credit: alloc.amount,
            memo: Some(memo),
        });
    }
    lines
}
