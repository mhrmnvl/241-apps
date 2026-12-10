use platform_core::error::AppError;
use serde_json::json;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::write_transfer_audit;
use crate::modules::accounts::{AccountRow, find_account_by_code_tx};
use crate::modules::cash_accounts::find_cash_account_by_id_tx;
use crate::modules::funds::{FundRow, find_fund_by_id_tx};
use crate::modules::ledger::{BalanceCheckMode, PostJournalInput, post_journal_tx};
use crate::modules::transfers::domain::{
    FundTransferJournalInput, FundTransferRecord, assert_active_cash_account,
    assert_operational_funds_for_transfer, build_fund_transfer_journal_lines,
    validate_transfer_basics,
};
use crate::modules::transfers::dto::{CreateFundTransferRequest, FundTransferDto};
use crate::modules::transfers::repo::fund_repo::{InsertFundTransferParams, insert_tx};
use crate::shared::enums::{DocPrefix, JournalSourceType};
use crate::state::FinanceState;

pub(in crate::modules::transfers) async fn execute(
    state: &FinanceState,
    req: CreateFundTransferRequest,
    actor_id: Uuid,
) -> Result<FundTransferDto, AppError> {
    let description = validate_transfer_basics(
        req.from_fund_id,
        req.to_fund_id,
        "Dana asal dan tujuan harus berbeda",
        req.amount,
        &req.description,
    )?;

    let mut tx = state.pool.begin().await?;
    let created = create_in_tx(&mut tx, &req, description, actor_id).await?;
    tx.commit().await?;

    write_transfer_audit(
        state,
        actor_id,
        "finance-fund-transfers.manage",
        "finance-fund-transfers",
        created.id,
        json!({
            "documentNumber": created.document_number,
            "transferDate": created.transfer_date.to_string(),
            "fromFundId": created.from_fund_id,
            "toFundId": created.to_fund_id,
        }),
    )
    .await;
    Ok(FundTransferDto::from(created))
}

async fn create_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    req: &CreateFundTransferRequest,
    description: String,
    actor_id: Uuid,
) -> Result<FundTransferRecord, AppError> {
    let cash = assert_active_cash_account(
        find_cash_account_by_id_tx(&mut **tx, req.cash_account_id).await?,
        "Akun kas",
    )?;
    let (from_fund, to_fund) = assert_operational_funds_for_transfer(
        find_fund_by_id_tx(&mut **tx, req.from_fund_id).await?,
        find_fund_by_id_tx(&mut **tx, req.to_fund_id).await?,
    )?;
    let (u3101, r3201) = load_equity_accounts_if_needed_tx(tx, &from_fund, &to_fund).await?;

    let transfer_id = Uuid::new_v4();
    let lines = build_fund_transfer_journal_lines(&FundTransferJournalInput {
        cash_coa_id: cash.coa_account_id,
        from_fund: &from_fund,
        to_fund: &to_fund,
        amount: req.amount,
        description: description.clone(),
        unrestricted_account: u3101.as_ref(),
        restricted_account: r3201.as_ref(),
    })?;
    let entry = post_journal_tx(
        tx,
        build_fund_transfer_post_input(req, transfer_id, &description, actor_id, lines),
    )
    .await?;

    insert_tx(
        tx,
        InsertFundTransferParams {
            id: transfer_id,
            document_number: entry.entry_number,
            transfer_date: req.transfer_date,
            cash_account_id: cash.id,
            from_fund_id: from_fund.id,
            to_fund_id: to_fund.id,
            amount: req.amount,
            description,
            created_by: actor_id,
            journal_entry_id: entry.id,
        },
    )
    .await
}

fn build_fund_transfer_post_input(
    req: &CreateFundTransferRequest,
    transfer_id: Uuid,
    description: &str,
    actor_id: Uuid,
    lines: Vec<crate::modules::ledger::PostJournalLineInput>,
) -> PostJournalInput {
    PostJournalInput {
        entry_date: req.transfer_date,
        description: description.to_owned(),
        source_type: JournalSourceType::FundTransfer,
        source_id: Some(transfer_id),
        source_ref: None,
        created_by: actor_id,
        entry_number: None,
        doc_prefix: Some(DocPrefix::Kt),
        lines,
        check_balances: BalanceCheckMode::Auto,
    }
}

async fn load_equity_accounts_if_needed_tx(
    tx: &mut Transaction<'_, Postgres>,
    from_fund: &FundRow,
    to_fund: &FundRow,
) -> Result<(Option<AccountRow>, Option<AccountRow>), AppError> {
    if from_fund.restriction == to_fund.restriction {
        return Ok((None, None));
    }
    let u3101 = find_account_by_code_tx(&mut **tx, "3101").await?;
    let r3201 = find_account_by_code_tx(&mut **tx, "3201").await?;
    Ok((u3101, r3201))
}
