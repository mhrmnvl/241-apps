use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::issuance::IssueBillInTxInput;
use crate::modules::accounts::find_account_by_code_tx;
use crate::modules::bills::domain::{
    BillAdjustmentJournalInput, BillIssuanceItemDraft, build_bill_adjustment_journal_lines,
    select_active_concession_for_date,
};
use crate::modules::bills::repo::{CreateBillInitialAdjustmentRepoInput, CreateBillItemRepoInput};
use crate::modules::fee_configs::ConcessionRow;
use crate::modules::fee_configs::domain::compute_concession_amount;
use crate::modules::ledger::{BalanceCheckMode, PostJournalInput, post_journal_tx};
use crate::shared::enums::{BillAdjustmentKind, DocPrefix, JournalSourceType};

pub(super) async fn build_items_and_waivers_tx(
    tx: &mut Transaction<'_, Postgres>,
    bill_id: Uuid,
    bill_number: &str,
    input: &IssueBillInTxInput<'_>,
) -> Result<
    (
        Vec<CreateBillItemRepoInput>,
        Vec<CreateBillInitialAdjustmentRepoInput>,
    ),
    AppError,
> {
    let mut items = Vec::with_capacity(input.items.len());
    let mut adjustments = Vec::new();
    let mut waiver_coa_id: Option<Uuid> = None;

    for draft in &input.items {
        let item_id = Uuid::new_v4();
        let adj = maybe_apply_concession_tx(
            tx,
            bill_id,
            item_id,
            bill_number,
            draft,
            input,
            &mut waiver_coa_id,
        )
        .await?;
        let waived_amount = adj.as_ref().map_or(0, |a| a.amount);
        if let Some(a) = adj {
            adjustments.push(a);
        }
        items.push(CreateBillItemRepoInput {
            id: item_id,
            payer_user_id: input.payer_user_id,
            fee_type_id: draft.fee_type_id,
            fund_id: draft.fund_id,
            category_id: draft.category_id,
            receivable_coa_id: draft.receivable_coa_id,
            revenue_coa_id: draft.revenue_coa_id,
            description: draft.description.clone(),
            period_year: input.period_year,
            period_month: input.period_month,
            amount: draft.amount,
            waived_amount,
        });
    }
    Ok((items, adjustments))
}

async fn maybe_apply_concession_tx(
    tx: &mut Transaction<'_, Postgres>,
    bill_id: Uuid,
    item_id: Uuid,
    bill_number: &str,
    draft: &BillIssuanceItemDraft,
    input: &IssueBillInTxInput<'_>,
    waiver_coa_cache: &mut Option<Uuid>,
) -> Result<Option<CreateBillInitialAdjustmentRepoInput>, AppError> {
    if input.is_opening_balance {
        return Ok(None);
    }
    let Some(concession) = select_active_concession_for_date(
        input.concessions,
        input.payer_user_id,
        draft.fee_type_id,
        input.issue_date,
    ) else {
        return Ok(None);
    };
    let computed = compute_concession_amount(
        draft.amount,
        concession.discount_type,
        concession.discount_value,
    );
    if computed <= 0 {
        return Ok(None);
    }
    let coa_id = resolve_waiver_coa_tx(tx, waiver_coa_cache).await?;
    let waiver_je = post_waiver_journal_tx(
        tx,
        bill_id,
        bill_number,
        draft,
        coa_id,
        computed,
        concession,
        input,
    )
    .await?;
    Ok(Some(CreateBillInitialAdjustmentRepoInput {
        id: Uuid::new_v4(),
        bill_item_id: item_id,
        kind: BillAdjustmentKind::Waiver,
        amount: computed,
        reason: concession.reason.clone(),
        approved_by_id: concession.approved_by_id,
        journal_entry_id: waiver_je,
    }))
}

async fn resolve_waiver_coa_tx(
    tx: &mut Transaction<'_, Postgres>,
    cached: &mut Option<Uuid>,
) -> Result<Uuid, AppError> {
    if let Some(id) = *cached {
        return Ok(id);
    }
    let account = find_account_by_code_tx(&mut **tx, "4901")
        .await?
        .ok_or_else(|| {
            AppError::not_found("SYSTEM_ACCOUNT_NOT_FOUND").with("accountCode", "4901")
        })?;
    *cached = Some(account.id);
    Ok(account.id)
}

#[expect(
    clippy::too_many_arguments,
    reason = "internal helper passing transaction context for auto-concession waiver journal"
)]
async fn post_waiver_journal_tx(
    tx: &mut Transaction<'_, Postgres>,
    bill_id: Uuid,
    bill_number: &str,
    draft: &BillIssuanceItemDraft,
    waiver_coa_id: Uuid,
    amount: i64,
    concession: &ConcessionRow,
    input: &IssueBillInTxInput<'_>,
) -> Result<Uuid, AppError> {
    let lines = build_bill_adjustment_journal_lines(&BillAdjustmentJournalInput {
        bill_number,
        adjustment_coa_id: waiver_coa_id,
        receivable_coa_id: draft.receivable_coa_id,
        fund_id: draft.fund_id,
        category_id: draft.category_id,
        amount,
        reason: &concession.reason,
    });
    let posted = post_journal_tx(
        tx,
        PostJournalInput {
            entry_date: input.issue_date,
            description: format!("Potongan {bill_number}: {}", concession.reason),
            source_type: JournalSourceType::BillWaiver,
            source_id: Some(bill_id),
            source_ref: None,
            created_by_id: input.actor_id,
            entry_number: None,
            doc_prefix: Some(DocPrefix::Ju),
            lines,
            check_balances: BalanceCheckMode::None,
        },
    )
    .await?;
    Ok(posted.id)
}
