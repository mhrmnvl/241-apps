use jiff::Timestamp;
use platform_core::error::AppError;
use serde_json::{Map, Value, json};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::{
    LoadRefsParams, PostCashTxJournalParams, load_and_validate_refs_tx,
    maybe_check_outflow_budget_tx, post_cash_tx_journal_tx, write_tx_audit,
};
use crate::modules::budgets::BudgetCheckResult;
use crate::modules::cash_transactions::domain::{
    CashTransactionRecord, assert_approvable_status, over_budget_audit_fields,
};
use crate::modules::cash_transactions::dto::{ApproveCashTransactionRequest, CashTransactionDto};
use crate::modules::cash_transactions::repo::reader::find_by_id_for_update_tx;
use crate::modules::cash_transactions::repo::writer::{ApproveCashTxParams, approve_tx};
use crate::shared::enums::CategoryDirection;
use crate::state::FinanceState;

pub(in crate::modules::cash_transactions) async fn execute(
    state: &FinanceState,
    id: Uuid,
    req: ApproveCashTransactionRequest,
    actor_id: Uuid,
) -> Result<CashTransactionDto, AppError> {
    let mut tx = state.pool.begin().await?;
    let (approved, check) = approve_in_tx(&mut tx, id, req.confirm_over_budget, actor_id).await?;
    tx.commit().await?;

    let meta = build_approve_audit_metadata(&approved, check.as_ref());
    write_tx_audit(
        state,
        actor_id,
        "finance-transactions.approve",
        approved.id,
        meta,
    )
    .await;
    Ok(CashTransactionDto::from(approved))
}

async fn approve_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    confirm_over_budget: bool,
    actor_id: Uuid,
) -> Result<(CashTransactionRecord, Option<BudgetCheckResult>), AppError> {
    let existing = find_by_id_for_update_tx(tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("CASH_TRANSACTION_NOT_FOUND"))?;
    assert_approvable_status(existing.direction, existing.status)?;
    let refs = load_existing_refs_tx(tx, &existing).await?;

    let check = maybe_check_outflow_budget_tx(
        tx,
        CategoryDirection::Outflow,
        existing.transaction_date,
        &refs,
        existing.amount,
        confirm_over_budget,
    )
    .await?;

    let entry = post_cash_tx_journal_tx(
        tx,
        PostCashTxJournalParams {
            tx_id: existing.id,
            direction: CategoryDirection::Outflow,
            transaction_date: existing.transaction_date,
            amount: existing.amount,
            entry_number: Some(existing.document_number),
            refs: &refs,
            actor_id,
        },
    )
    .await?;

    let approved = approve_tx(
        tx,
        ApproveCashTxParams {
            id: existing.id,
            approved_by_id: actor_id,
            approved_at: Timestamp::now(),
            journal_entry_id: entry.id,
            budget_warning_confirmed: confirm_over_budget,
        },
    )
    .await?;
    Ok((approved, check))
}

async fn load_existing_refs_tx(
    tx: &mut Transaction<'_, Postgres>,
    existing: &CashTransactionRecord,
) -> Result<crate::modules::cash_transactions::domain::ValidatedCashTxRefs, AppError> {
    load_and_validate_refs_tx(
        tx,
        LoadRefsParams {
            direction: existing.direction,
            cash_account_id: existing.cash_account_id,
            fund_id: existing.fund_id,
            category_id: existing.category_id,
            amount: existing.amount,
            description: &existing.description,
            counterparty: existing.counterparty.as_deref(),
        },
    )
    .await
}

fn build_approve_audit_metadata(
    approved: &CashTransactionRecord,
    check: Option<&BudgetCheckResult>,
) -> Value {
    let mut meta = Map::from_iter([
        ("documentNumber".to_owned(), json!(approved.document_number)),
        (
            "journalEntryId".to_owned(),
            json!(approved.journal_entry_id),
        ),
        (
            "transactionDate".to_owned(),
            json!(approved.transaction_date.to_string()),
        ),
        (
            "budgetWarningConfirmed".to_owned(),
            json!(approved.budget_warning_confirmed),
        ),
    ]);
    if let Some(extra) = over_budget_audit_fields(check) {
        meta.extend(extra);
    }
    Value::Object(meta)
}
