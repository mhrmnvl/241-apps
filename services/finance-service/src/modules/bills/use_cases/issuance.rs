use std::collections::HashMap;

use chrono::NaiveDate;
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::issuance_setup::{
    load_funds_map_tx, lock_and_check_monthly_tx, resolve_net_asset_ids_tx,
};
use super::issuance_waivers::build_items_and_waivers_tx;
use crate::modules::bills::domain::{
    BillIssuanceItemDraft, BillIssueJournalInput, BillRow, NetAssetAccountIds,
    build_bill_issue_journal_lines, compute_bill_status, truncate_chars,
};
use crate::modules::bills::repo::CreateBillRepoInput;
use crate::modules::bills::repo::bill_insert::insert_bill_tx;
use crate::modules::fee_configs::ConcessionRow;
use crate::modules::funds::FundRow;
use crate::modules::ledger::{
    BalanceCheckMode, PostJournalInput, next_document_number_tx, post_journal_tx,
};
use crate::shared::enums::{BillStatus, DocPrefix, JournalSourceType, PayerKind};

pub(super) struct IssueBillInTxInput<'a> {
    pub payer_user_id: Uuid,
    pub payer_kind: PayerKind,
    pub payer_name_snapshot: String,
    pub payer_code_snapshot: String,
    pub admission_application_id: Option<Uuid>,
    pub student_id: Option<Uuid>,
    pub academic_year_id: Uuid,
    pub semester_id: Option<Uuid>,
    pub period_year: Option<i32>,
    pub period_month: Option<i32>,
    pub issue_date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    pub is_opening_balance: bool,
    pub fee_package_id: Option<Uuid>,
    pub max_installment_semesters: Option<i32>,
    pub note: Option<String>,
    pub actor_id: Uuid,
    pub items: Vec<BillIssuanceItemDraft>,
    pub concessions: &'a [ConcessionRow],
}

pub(super) async fn issue_bill_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: IssueBillInTxInput<'_>,
) -> Result<BillRow, AppError> {
    lock_and_check_monthly_tx(tx, &input).await?;
    let funds_by_id = load_funds_map_tx(tx, &input.items).await?;
    let net_asset_ids =
        resolve_net_asset_ids_tx(tx, input.is_opening_balance, &funds_by_id).await?;

    let bill_id = Uuid::new_v4();
    let bill_number = next_document_number_tx(tx, DocPrefix::Inv, input.issue_date).await?;
    let issue_journal_id = post_issue_journal_tx(
        tx,
        bill_id,
        &bill_number,
        &input,
        &funds_by_id,
        net_asset_ids,
    )
    .await?;

    let (items, adjustments) =
        build_items_and_waivers_tx(tx, bill_id, &bill_number, &input).await?;
    let total_amount: i64 = items.iter().map(|i| i.amount).sum();
    let waived_amount: i64 = items.iter().map(|i| i.waived_amount).sum();
    let status = compute_bill_status(BillStatus::Open, total_amount, waived_amount, 0, 0);

    let repo_input = build_create_bill_input(
        bill_id,
        bill_number,
        issue_journal_id,
        total_amount,
        waived_amount,
        status,
        input,
        items,
        adjustments,
    );
    insert_bill_tx(tx, &repo_input).await
}

#[expect(
    clippy::too_many_arguments,
    reason = "assembles CreateBillRepoInput from resolved issuance components"
)]
fn build_create_bill_input(
    bill_id: Uuid,
    bill_number: String,
    issue_journal_entry_id: Uuid,
    total_amount: i64,
    waived_amount: i64,
    status: BillStatus,
    input: IssueBillInTxInput<'_>,
    items: Vec<crate::modules::bills::repo::CreateBillItemRepoInput>,
    adjustments: Vec<crate::modules::bills::repo::CreateBillInitialAdjustmentRepoInput>,
) -> CreateBillRepoInput {
    CreateBillRepoInput {
        id: bill_id,
        bill_number,
        payer_user_id: input.payer_user_id,
        payer_kind: input.payer_kind,
        payer_name_snapshot: truncate_chars(&input.payer_name_snapshot, 150),
        payer_code_snapshot: truncate_chars(&input.payer_code_snapshot, 60),
        admission_application_id: input.admission_application_id,
        student_id: input.student_id,
        academic_year_id: input.academic_year_id,
        semester_id: input.semester_id,
        period_year: input.period_year,
        period_month: input.period_month,
        issue_date: input.issue_date,
        due_date: input.due_date,
        is_opening_balance: input.is_opening_balance,
        fee_package_id: input.fee_package_id,
        total_amount,
        waived_amount,
        status,
        max_installment_semesters: input.max_installment_semesters,
        note: input.note,
        issue_journal_entry_id,
        created_by: input.actor_id,
        items,
        adjustments,
    }
}

async fn post_issue_journal_tx(
    tx: &mut Transaction<'_, Postgres>,
    bill_id: Uuid,
    bill_number: &str,
    input: &IssueBillInTxInput<'_>,
    funds_by_id: &HashMap<Uuid, FundRow>,
    net_asset_ids: NetAssetAccountIds,
) -> Result<Uuid, AppError> {
    let lines = build_bill_issue_journal_lines(&BillIssueJournalInput {
        bill_number,
        payer_name_snapshot: &input.payer_name_snapshot,
        is_opening_balance: input.is_opening_balance,
        items: &input.items,
        funds_by_id,
        net_asset_ids,
    })?;
    let (label, source_type) = if input.is_opening_balance {
        ("Saldo awal tagihan", JournalSourceType::OpeningBalance)
    } else {
        ("Penerbitan tagihan", JournalSourceType::BillIssue)
    };
    let posted = post_journal_tx(
        tx,
        PostJournalInput {
            entry_date: input.issue_date,
            description: format!("{label} {bill_number} ({})", input.payer_name_snapshot),
            source_type,
            source_id: Some(bill_id),
            source_ref: None,
            created_by: input.actor_id,
            entry_number: Some(bill_number.to_owned()),
            doc_prefix: None,
            lines,
            check_balances: BalanceCheckMode::None,
        },
    )
    .await?;
    Ok(posted.id)
}
