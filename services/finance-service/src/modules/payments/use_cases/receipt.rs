use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::bills::{
    BillRow, compute_bill_item_remaining, compute_bill_remaining, find_bills_by_ids,
};
use crate::modules::cash_accounts::find_cash_account_by_id_tx;
use crate::modules::payments::domain::PaymentRow;
use crate::modules::payments::dto::{
    PaymentReceiptBillDto, PaymentReceiptDto, PaymentReceiptItemDto,
};
use crate::modules::payments::repo::reader;
use crate::platform::identity_lookup::SchoolProfileRef;
use crate::state::FinanceState;

const DEFAULT_SCHOOL_NAME: &str = "MTs Persis 241 Al-Ikhlash";

pub async fn execute(
    state: &FinanceState,
    id: Uuid,
    expected_payer_user_id: Option<Uuid>,
) -> Result<PaymentReceiptDto, AppError> {
    let payment = reader::find_by_id(&state.pool, id)
        .await?
        .filter(|row| expected_payer_user_id.is_none_or(|uid| row.payer_user_id == uid))
        .ok_or_else(|| AppError::not_found("PAYMENT_NOT_FOUND"))?;

    let bill_ids = unique_ordered_bill_ids(&payment);
    let loaded_bills = find_bills_by_ids(&state.pool, &bill_ids).await?;
    let cash_account = find_cash_account_by_id_tx(&state.pool, payment.cash_account_id).await?;
    let school = load_school_profile_fail_soft(state).await;

    let bills_by_id: HashMap<Uuid, &BillRow> = loaded_bills.iter().map(|b| (b.id, b)).collect();
    let items = build_receipt_items(&payment, &bills_by_id)?;
    let bills = build_receipt_bills(&bill_ids, &bills_by_id)?;
    let primary_bill = bill_ids
        .first()
        .and_then(|bid| bills_by_id.get(bid))
        .copied();
    let remaining_amount = bills.iter().map(|b| b.remaining_amount).sum();

    Ok(PaymentReceiptDto {
        school,
        payment_id: payment.id,
        receipt_number: payment.receipt_number,
        payment_date: payment.payment_date,
        payer_user_id: payment.payer_user_id,
        payer_kind: primary_bill.map(|b| b.payer_kind),
        payer_name: primary_bill.map_or_default(|b| b.payer_name_snapshot.clone()),
        payer_code: primary_bill.map_or_default(|b| b.payer_code_snapshot.clone()),
        cash_account_id: payment.cash_account_id,
        cash_account_name: cash_account.map(|ca| ca.name),
        payment_method: payment.payment_method,
        total_amount: payment.total_amount,
        remaining_amount,
        status: payment.status,
        note: payment.note,
        void_reason: payment.void_reason,
        voided_by_id: payment.voided_by_id,
        voided_by_name: None,
        voided_at: payment.voided_at,
        received_by_id: payment.received_by_id,
        received_by_name: None,
        journal_entry_id: payment.journal_entry_id,
        created_at: payment.created_at,
        items,
        bills,
    })
}

fn unique_ordered_bill_ids(payment: &PaymentRow) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    let mut ordered = Vec::new();
    for alloc in &payment.allocations {
        if seen.insert(alloc.bill_id) {
            ordered.push(alloc.bill_id);
        }
    }
    ordered
}

fn build_receipt_items(
    payment: &PaymentRow,
    bills_by_id: &HashMap<Uuid, &BillRow>,
) -> Result<Vec<PaymentReceiptItemDto>, AppError> {
    payment
        .allocations
        .iter()
        .map(|alloc| {
            let bill = bills_by_id
                .get(&alloc.bill_id)
                .ok_or_else(|| AppError::not_found("BILL_NOT_FOUND"))?;
            let item = bill
                .items
                .iter()
                .find(|candidate| candidate.id == alloc.bill_item_id)
                .ok_or_else(|| AppError::not_found("BILL_ITEM_NOT_FOUND"))?;
            Ok(PaymentReceiptItemDto {
                allocation_id: alloc.id,
                bill_id: bill.id,
                bill_number: bill.bill_number.clone(),
                bill_item_id: item.id,
                description: item.description.clone(),
                amount: alloc.amount,
                bill_item_total_amount: item.amount,
                bill_item_paid_amount: item.paid_amount,
                bill_item_remaining_amount: compute_bill_item_remaining(item),
            })
        })
        .collect()
}

fn build_receipt_bills(
    bill_ids: &[Uuid],
    bills_by_id: &HashMap<Uuid, &BillRow>,
) -> Result<Vec<PaymentReceiptBillDto>, AppError> {
    bill_ids
        .iter()
        .map(|bill_id| {
            let bill = bills_by_id
                .get(bill_id)
                .ok_or_else(|| AppError::not_found("BILL_NOT_FOUND"))?;
            Ok(PaymentReceiptBillDto {
                bill_id: bill.id,
                bill_number: bill.bill_number.clone(),
                total_amount: bill.total_amount,
                waived_amount: bill.waived_amount,
                written_off_amount: bill.written_off_amount,
                paid_amount: bill.paid_amount,
                remaining_amount: compute_bill_remaining(bill),
                status: bill.status,
            })
        })
        .collect()
}

async fn load_school_profile_fail_soft(state: &FinanceState) -> SchoolProfileRef {
    let profile = match state.identity_lookup.get_school_profile().await {
        Ok(p) => p,
        Err(err) => {
            tracing::warn!(error = %err, "school profile lookup failed for receipt; using default");
            None
        }
    };
    let name = profile
        .as_ref()
        .map(|p| p.name.trim())
        .filter(|n| !n.is_empty())
        .unwrap_or(DEFAULT_SCHOOL_NAME)
        .to_owned();
    SchoolProfileRef {
        name,
        email: profile.as_ref().and_then(|p| p.email.clone()),
        phone: profile.as_ref().and_then(|p| p.phone.clone()),
        nsm: profile.as_ref().and_then(|p| p.nsm.clone()),
        npsn: profile.as_ref().and_then(|p| p.npsn.clone()),
        address: profile.as_ref().and_then(|p| p.address.clone()),
    }
}
