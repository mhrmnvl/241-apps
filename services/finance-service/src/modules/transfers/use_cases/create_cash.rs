use platform_core::error::AppError;
use serde_json::json;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::write_transfer_audit;
use crate::modules::cash_accounts::find_cash_account_by_id_tx;
use crate::modules::funds::find_fund_by_id_tx;
use crate::modules::ledger::{
    BalanceCheckMode, PostJournalInput, post_journal_tx, read_balances_snapshot,
};
use crate::modules::transfers::domain::{
    CashTransferRecord, assert_active_cash_account, assert_active_fund,
    build_cash_transfer_journal_lines, validate_transfer_basics,
};
use crate::modules::transfers::dto::{CashTransferDto, CreateCashTransferRequest};
use crate::modules::transfers::repo::cash_repo::{InsertCashTransferParams, insert_tx};
use crate::shared::enums::{DocPrefix, JournalSourceType};
use crate::state::FinanceState;

pub(in crate::modules::transfers) async fn execute(
    state: &FinanceState,
    req: CreateCashTransferRequest,
    actor_id: Uuid,
) -> Result<CashTransferDto, AppError> {
    let description = validate_transfer_basics(
        req.from_cash_account_id,
        req.to_cash_account_id,
        "Akun kas asal dan tujuan harus berbeda",
        req.amount,
        &req.description,
    )?;

    let mut tx = state.pool.begin().await?;
    let created = create_in_tx(&mut tx, &req, description, actor_id).await?;
    tx.commit().await?;

    write_transfer_audit(
        state,
        actor_id,
        "finance-cash-transfers.create",
        "finance-cash-transfers",
        created.id,
        json!({
            "documentNumber": created.document_number,
            "transferDate": created.transfer_date.to_string(),
            "fromCashAccountId": created.from_cash_account_id,
            "toCashAccountId": created.to_cash_account_id,
            "fundId": created.fund_id,
        }),
    )
    .await;
    Ok(CashTransferDto::from(created))
}

async fn create_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    req: &CreateCashTransferRequest,
    description: String,
    actor_id: Uuid,
) -> Result<CashTransferRecord, AppError> {
    let from = assert_active_cash_account(
        find_cash_account_by_id_tx(&mut **tx, req.from_cash_account_id).await?,
        "Akun kas asal",
    )?;
    let to = assert_active_cash_account(
        find_cash_account_by_id_tx(&mut **tx, req.to_cash_account_id).await?,
        "Akun kas tujuan",
    )?;
    let fund = assert_active_fund(find_fund_by_id_tx(&mut **tx, req.fund_id).await?, "Dana")?;
    let transfer_id = Uuid::new_v4();
    let lines = build_cash_transfer_journal_lines(
        from.coa_account_id,
        to.coa_account_id,
        fund.id,
        req.amount,
        &description,
    );
    let entry = post_journal_tx(
        tx,
        build_cash_transfer_post_input(req, transfer_id, &description, actor_id, lines),
    )
    .await?;
    assert_fund_balance_sufficient_tx(tx, fund.id, req.amount).await?;

    insert_tx(
        tx,
        InsertCashTransferParams {
            id: transfer_id,
            document_number: entry.entry_number,
            transfer_date: req.transfer_date,
            from_cash_account_id: from.id,
            to_cash_account_id: to.id,
            fund_id: fund.id,
            amount: req.amount,
            description,
            created_by: actor_id,
            journal_entry_id: entry.id,
        },
    )
    .await
}

fn build_cash_transfer_post_input(
    req: &CreateCashTransferRequest,
    transfer_id: Uuid,
    description: &str,
    actor_id: Uuid,
    lines: Vec<crate::modules::ledger::PostJournalLineInput>,
) -> PostJournalInput {
    PostJournalInput {
        entry_date: req.transfer_date,
        description: description.to_owned(),
        source_type: JournalSourceType::CashTransfer,
        source_id: Some(transfer_id),
        source_ref: None,
        created_by: actor_id,
        entry_number: None,
        doc_prefix: Some(DocPrefix::Kt),
        lines,
        check_balances: BalanceCheckMode::Auto,
    }
}

async fn assert_fund_balance_sufficient_tx(
    tx: &mut Transaction<'_, Postgres>,
    fund_id: Uuid,
    amount: i64,
) -> Result<(), AppError> {
    let snapshot = read_balances_snapshot(&mut **tx, &[], &[fund_id]).await?;
    let fund_balance = snapshot
        .fund_cash_balances
        .get(&fund_id)
        .copied()
        .unwrap_or(0);
    if fund_balance < amount {
        return Err(AppError::conflict(
            "INSUFFICIENT_BALANCE",
            "Saldo kas dana tidak mencukupi",
        ));
    }
    Ok(())
}
