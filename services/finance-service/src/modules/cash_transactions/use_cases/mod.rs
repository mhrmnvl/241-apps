pub(in crate::modules::cash_transactions) mod approve;
pub(in crate::modules::cash_transactions) mod create;
pub(in crate::modules::cash_transactions) mod download_proof;
pub(in crate::modules::cash_transactions) mod get;
pub(in crate::modules::cash_transactions) mod list;
pub(in crate::modules::cash_transactions) mod reject;
pub(in crate::modules::cash_transactions) mod submit;
pub(in crate::modules::cash_transactions) mod update;
pub(in crate::modules::cash_transactions) mod upload_proof;
pub(in crate::modules::cash_transactions) mod void;

use chrono::NaiveDate;
use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::Value;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::budgets::{BudgetCheckResult, check_outflow_tx};
use crate::modules::cash_accounts::find_cash_account_by_id_tx;
use crate::modules::cash_transactions::domain::{
    CashTxJournalInput, CashTxRefsInput, ValidatedCashTxRefs, assert_over_budget_confirmed,
    build_cash_tx_journal_lines, validate_cash_tx_refs,
};
use crate::modules::funds::{find_category_by_id_tx, find_fund_by_id_tx};
use crate::modules::ledger::{BalanceCheckMode, PostJournalInput, PostedJournal, post_journal_tx};
use crate::shared::enums::{CategoryDirection, DocPrefix, JournalSourceType};
use crate::state::FinanceState;

pub(super) struct LoadRefsParams<'a> {
    pub direction: CategoryDirection,
    pub cash_account_id: Uuid,
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub amount: i64,
    pub description: &'a str,
    pub counterparty: Option<&'a str>,
}

pub(super) struct PostCashTxJournalParams<'a> {
    pub tx_id: Uuid,
    pub direction: CategoryDirection,
    pub transaction_date: NaiveDate,
    pub amount: i64,
    pub entry_number: Option<String>,
    pub refs: &'a ValidatedCashTxRefs,
    pub actor_id: Uuid,
}

pub(super) async fn load_and_validate_refs_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: LoadRefsParams<'_>,
) -> Result<ValidatedCashTxRefs, AppError> {
    let cash_account = find_cash_account_by_id_tx(&mut **tx, params.cash_account_id).await?;
    let fund = find_fund_by_id_tx(&mut **tx, params.fund_id).await?;
    let category = find_category_by_id_tx(&mut **tx, params.category_id).await?;
    validate_cash_tx_refs(CashTxRefsInput {
        direction: params.direction,
        amount: params.amount,
        description: params.description,
        counterparty: params.counterparty,
        cash_account,
        fund,
        category,
    })
}

pub(super) async fn post_cash_tx_journal_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: PostCashTxJournalParams<'_>,
) -> Result<PostedJournal, AppError> {
    let (prefix, source_type, check_balances) = match params.direction {
        CategoryDirection::Inflow => (
            DocPrefix::Km,
            JournalSourceType::CashInflow,
            BalanceCheckMode::None,
        ),
        CategoryDirection::Outflow => (
            DocPrefix::Kk,
            JournalSourceType::CashOutflow,
            BalanceCheckMode::Auto,
        ),
    };
    let doc_prefix = if params.entry_number.is_some() {
        None
    } else {
        Some(prefix)
    };
    let lines = build_cash_tx_journal_lines(CashTxJournalInput {
        direction: params.direction,
        cash_coa_account_id: params.refs.cash_account.coa_account_id,
        category_coa_account_id: params.refs.category.coa_account_id,
        fund_id: params.refs.fund.id,
        category_id: params.refs.category.id,
        amount: params.amount,
        description: params.refs.description.clone(),
        counterparty: params.refs.counterparty.clone(),
    });
    post_journal_tx(
        tx,
        PostJournalInput {
            entry_date: params.transaction_date,
            description: params.refs.description.clone(),
            source_type,
            source_id: Some(params.tx_id),
            source_ref: None,
            created_by: params.actor_id,
            entry_number: params.entry_number,
            doc_prefix,
            lines,
            check_balances,
        },
    )
    .await
}

pub(super) async fn maybe_check_outflow_budget_tx(
    tx: &mut Transaction<'_, Postgres>,
    direction: CategoryDirection,
    transaction_date: NaiveDate,
    refs: &ValidatedCashTxRefs,
    amount: i64,
    confirm_over_budget: bool,
) -> Result<Option<BudgetCheckResult>, AppError> {
    if direction != CategoryDirection::Outflow {
        return Ok(None);
    }
    let check =
        check_outflow_tx(tx, transaction_date, refs.fund.id, refs.category.id, amount).await?;
    assert_over_budget_confirmed(&check, confirm_over_budget)?;
    Ok(Some(check))
}

pub(super) async fn write_tx_audit(
    state: &FinanceState,
    actor_id: Uuid,
    action: &str,
    resource_id: Uuid,
    metadata: Value,
) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_id.to_string()),
            action: action.to_owned(),
            resource: "finance-transactions".to_owned(),
            resource_id: Some(resource_id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
