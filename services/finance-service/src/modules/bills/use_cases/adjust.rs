use chrono::NaiveDate;
use platform_core::error::AppError;
use serde_json::json;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::write_bill_audit;
use crate::modules::accounts::find_account_by_code_tx;
use crate::modules::bills::domain::{
    BillAdjustmentJournalInput, BillItemRow, BillRow, MAX_REASON_LEN, assert_bill_adjustable,
    build_bill_adjustment_journal_lines, compute_bill_status, validate_required_reason,
};
use crate::modules::bills::dto::{AdjustBillRequest, StudentBillDto};
use crate::modules::bills::repo::ApplyAdjustmentRepoInput;
use crate::modules::bills::repo::reader::find_by_id_for_update_tx;
use crate::modules::bills::repo::writer::apply_adjustment_tx;
use crate::modules::ledger::{BalanceCheckMode, PostJournalInput, post_journal_tx};
use crate::shared::date::today_jakarta;
use crate::shared::enums::{BillAdjustmentKind, DocPrefix, JournalSourceType};
use crate::state::FinanceState;

pub(in crate::modules::bills) async fn execute(
    state: &FinanceState,
    id: Uuid,
    req: AdjustBillRequest,
    actor_id: Uuid,
) -> Result<StudentBillDto, AppError> {
    let reason = validate_required_reason(&req.reason, "Alasan penyesuaian", MAX_REASON_LEN)?;
    let adjustment_date = req
        .adjustment_date
        .unwrap_or_else(|| today_jakarta(state.tz));

    let mut tx = state.pool.begin().await?;
    let updated =
        apply_adjustment_in_tx(&mut tx, id, &req, &reason, adjustment_date, actor_id).await?;
    tx.commit().await?;

    write_bill_audit(
        state,
        actor_id,
        "finance-bills.adjust",
        Some(updated.id),
        json!({
            "billNumber": updated.bill_number,
            "kind": req.kind.as_str(),
            "billItemId": req.item_id,
            "amount": req.amount,
            "adjustmentDate": adjustment_date.to_string(),
            "status": updated.status.as_str(),
            "reason": reason,
        }),
    )
    .await;

    Ok(StudentBillDto::from(updated))
}

async fn apply_adjustment_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    req: &AdjustBillRequest,
    reason: &str,
    adjustment_date: NaiveDate,
    actor_id: Uuid,
) -> Result<BillRow, AppError> {
    let bill = find_by_id_for_update_tx(tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Tagihan tidak ditemukan"))?;
    let item = assert_bill_adjustable(&bill, req.item_id, req.amount)?.clone();
    let journal_id =
        post_adjustment_journal_tx(tx, &bill, &item, req, reason, adjustment_date, actor_id)
            .await?;

    let (bill_waived, bill_wo, item_waived, item_wo) =
        compute_adjusted_totals(&bill, &item, req.kind, req.amount);
    let new_bill_status = compute_bill_status(
        bill.status,
        bill.total_amount,
        bill_waived,
        bill_wo,
        bill.paid_amount,
    );
    apply_adjustment_tx(
        tx,
        &ApplyAdjustmentRepoInput {
            id: Uuid::new_v4(),
            bill_id: bill.id,
            bill_item_id: item.id,
            kind: req.kind,
            amount: req.amount,
            reason: reason.to_owned(),
            approved_by: actor_id,
            journal_entry_id: journal_id,
            new_bill_waived_amount: bill_waived,
            new_bill_written_off_amount: bill_wo,
            new_bill_status,
            new_item_waived_amount: item_waived,
            new_item_written_off_amount: item_wo,
        },
    )
    .await
}

async fn post_adjustment_journal_tx(
    tx: &mut Transaction<'_, Postgres>,
    bill: &BillRow,
    item: &BillItemRow,
    req: &AdjustBillRequest,
    reason: &str,
    adjustment_date: NaiveDate,
    actor_id: Uuid,
) -> Result<Uuid, AppError> {
    let (coa_code, source_type, label) = match req.kind {
        BillAdjustmentKind::Waiver => ("4901", JournalSourceType::BillWaiver, "Potongan"),
        BillAdjustmentKind::Writeoff => (
            "5107",
            JournalSourceType::BillWriteoff,
            "Penghapusan piutang",
        ),
    };
    let adj_coa = find_account_by_code_tx(&mut **tx, coa_code)
        .await?
        .ok_or_else(|| {
            AppError::not_found(format!("Akun sistem COA {coa_code} tidak ditemukan"))
        })?;
    let lines = build_bill_adjustment_journal_lines(&BillAdjustmentJournalInput {
        bill_number: &bill.bill_number,
        adjustment_coa_id: adj_coa.id,
        receivable_coa_id: item.receivable_coa_id,
        fund_id: item.fund_id,
        category_id: item.category_id,
        amount: req.amount,
        reason,
    });
    let journal = post_journal_tx(
        tx,
        PostJournalInput {
            entry_date: adjustment_date,
            description: format!("{label} {}: {reason}", bill.bill_number),
            source_type,
            source_id: Some(bill.id),
            source_ref: None,
            created_by: actor_id,
            entry_number: None,
            doc_prefix: Some(DocPrefix::Ju),
            lines,
            check_balances: BalanceCheckMode::None,
        },
    )
    .await?;
    Ok(journal.id)
}

const fn compute_adjusted_totals(
    bill: &BillRow,
    item: &BillItemRow,
    kind: BillAdjustmentKind,
    amount: i64,
) -> (i64, i64, i64, i64) {
    match kind {
        BillAdjustmentKind::Waiver => (
            bill.waived_amount + amount,
            bill.written_off_amount,
            item.waived_amount + amount,
            item.written_off_amount,
        ),
        BillAdjustmentKind::Writeoff => (
            bill.waived_amount,
            bill.written_off_amount + amount,
            item.waived_amount,
            item.written_off_amount + amount,
        ),
    }
}
