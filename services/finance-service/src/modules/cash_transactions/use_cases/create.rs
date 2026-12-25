use jiff::Timestamp;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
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
    CashTransactionRecord, ValidatedCashTxRefs, over_budget_audit_fields,
};
use crate::modules::cash_transactions::dto::{CashTransactionDto, CreateCashTransactionRequest};
use crate::modules::cash_transactions::repo::writer::{InsertCashTxParams, insert_tx};
use crate::modules::ledger::{assert_open_period_tx, next_document_number_tx};
use crate::shared::enums::{CashTransactionStatus, CategoryDirection, DocPrefix};
use crate::state::FinanceState;

pub(in crate::modules::cash_transactions) async fn execute(
    state: &FinanceState,
    user: &AuthenticatedUser,
    req: CreateCashTransactionRequest,
) -> Result<CashTransactionDto, AppError> {
    assert_create_flags_permission(user, &req)?;
    let actor_id = user.user_uuid()?;
    let mut tx = state.pool.begin().await?;
    let refs = load_and_validate_refs_tx(
        &mut tx,
        LoadRefsParams {
            direction: req.direction,
            cash_account_id: req.cash_account_id,
            fund_id: req.fund_id,
            category_id: req.category_id,
            amount: req.amount,
            description: &req.description,
            counterparty: req.counterparty.as_deref(),
        },
    )
    .await?;

    let should_post = req.direction == CategoryDirection::Inflow || req.approve_immediately;
    let (created, check) = if should_post {
        create_and_post_tx(&mut tx, &req, refs, actor_id).await?
    } else {
        (
            create_unposted_tx(&mut tx, &req, refs, actor_id).await?,
            None,
        )
    };
    tx.commit().await?;

    let approved_outflow = created.status == CashTransactionStatus::Approved
        && created.direction == CategoryDirection::Outflow;
    let action = if approved_outflow {
        "finance-transactions.approve"
    } else {
        "finance-transactions.create"
    };
    let meta = build_audit_metadata(&created, approved_outflow, check.as_ref());
    write_tx_audit(state, actor_id, action, created.id, meta).await;
    Ok(CashTransactionDto::from(created))
}

fn assert_create_flags_permission(
    user: &AuthenticatedUser,
    req: &CreateCashTransactionRequest,
) -> Result<(), AppError> {
    if req.direction != CategoryDirection::Outflow {
        return Ok(());
    }
    if req.approve_immediately {
        return assert_permissions(user, &["finance-transactions.approve"]);
    }
    if req.submit_immediately {
        return assert_permissions(user, &["finance-transactions.submit"]);
    }
    Ok(())
}

async fn create_and_post_tx(
    tx: &mut Transaction<'_, Postgres>,
    req: &CreateCashTransactionRequest,
    refs: ValidatedCashTxRefs,
    actor_id: Uuid,
) -> Result<(CashTransactionRecord, Option<BudgetCheckResult>), AppError> {
    let is_outflow = req.direction == CategoryDirection::Outflow;
    let check = maybe_check_outflow_budget_tx(
        tx,
        req.direction,
        req.transaction_date,
        &refs,
        req.amount,
        req.confirm_over_budget,
    )
    .await?;
    let tx_id = Uuid::new_v4();
    let entry = post_cash_tx_journal_tx(
        tx,
        PostCashTxJournalParams {
            tx_id,
            direction: req.direction,
            transaction_date: req.transaction_date,
            amount: req.amount,
            entry_number: None,
            refs: &refs,
            actor_id,
        },
    )
    .await?;
    let created = insert_tx(
        tx,
        InsertCashTxParams {
            id: tx_id,
            document_number: entry.entry_number,
            direction: req.direction,
            transaction_date: req.transaction_date,
            cash_account_id: refs.cash_account.id,
            fund_id: refs.fund.id,
            category_id: refs.category.id,
            amount: req.amount,
            description: refs.description,
            counterparty: refs.counterparty,
            status: CashTransactionStatus::Approved,
            budget_warning_confirmed: is_outflow && req.confirm_over_budget,
            created_by_id: actor_id,
            submitted_at: None,
            approved_by_id: Some(actor_id),
            approved_at: Some(Timestamp::now()),
            journal_entry_id: Some(entry.id),
        },
    )
    .await?;
    Ok((created, check))
}

async fn create_unposted_tx(
    tx: &mut Transaction<'_, Postgres>,
    req: &CreateCashTransactionRequest,
    refs: ValidatedCashTxRefs,
    actor_id: Uuid,
) -> Result<CashTransactionRecord, AppError> {
    assert_open_period_tx(tx, req.transaction_date).await?;
    let doc_no = next_document_number_tx(tx, DocPrefix::Kk, req.transaction_date).await?;
    let (status, submitted_at) = if req.submit_immediately {
        (
            CashTransactionStatus::PendingApproval,
            Some(Timestamp::now()),
        )
    } else {
        (CashTransactionStatus::Draft, None)
    };
    insert_tx(
        tx,
        InsertCashTxParams {
            id: Uuid::new_v4(),
            document_number: doc_no,
            direction: req.direction,
            transaction_date: req.transaction_date,
            cash_account_id: refs.cash_account.id,
            fund_id: refs.fund.id,
            category_id: refs.category.id,
            amount: req.amount,
            description: refs.description,
            counterparty: refs.counterparty,
            status,
            budget_warning_confirmed: false,
            created_by_id: actor_id,
            submitted_at,
            approved_by_id: None,
            approved_at: None,
            journal_entry_id: None,
        },
    )
    .await
}

fn build_audit_metadata(
    created: &CashTransactionRecord,
    approved_outflow: bool,
    check: Option<&BudgetCheckResult>,
) -> Value {
    let mut meta = Map::from_iter([
        ("documentNumber".to_owned(), json!(created.document_number)),
        ("direction".to_owned(), json!(created.direction)),
        ("status".to_owned(), json!(created.status)),
        (
            "transactionDate".to_owned(),
            json!(created.transaction_date.to_string()),
        ),
    ]);
    if approved_outflow {
        meta.insert("journalEntryId".to_owned(), json!(created.journal_entry_id));
        meta.insert(
            "budgetWarningConfirmed".to_owned(),
            json!(created.budget_warning_confirmed),
        );
        if let Some(extra) = over_budget_audit_fields(check) {
            meta.extend(extra);
        }
    }
    Value::Object(meta)
}
