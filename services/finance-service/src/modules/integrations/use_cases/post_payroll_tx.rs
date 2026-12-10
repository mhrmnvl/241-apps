use std::collections::HashMap;

use chrono::NaiveDate;
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::map_duplicate_source_ref;
use crate::modules::accounts::{AccountRow, find_account_by_code_tx};
use crate::modules::cash_accounts::{CashAccountRow, find_cash_account_by_id_tx};
use crate::modules::funds::{
    CategoryRow, FundRow, find_funds_by_ids_tx, list_active_categories_by_fund_ids_tx,
};
use crate::modules::integrations::domain::PostedIntegrationJournalRef;
use crate::modules::integrations::domain::payroll::{
    PAYROLL_EXPENSE_COA_CODE, PayrollFundAllocationInput, PayrollLineAllocation,
    ResolvedPayrollFundAllocation, ValidatedPayrollPost, build_payroll_import_journal_lines,
    build_payroll_journal_description, payroll_source_ref, resolve_payroll_line_allocations,
    validate_payroll_contra_account, validate_payroll_delta_and_funds,
};
use crate::modules::integrations::repo::find_posted_by_source_refs;
use crate::modules::ledger::{
    BalanceCheckMode, PostJournalInput, PostedJournal, acquire_advisory_locks_tx, post_journal_tx,
};
use crate::platform::payroll_runs::PayrollRunRef;
use crate::shared::enums::{DocPrefix, JournalSourceType};
use crate::shared::lock_keys::payroll_period_lock_key;
use crate::state::FinanceState;

pub(super) struct PostPayrollTxParams<'a> {
    pub target_run: &'a PayrollRunRef,
    pub same_period_refs: &'a [String],
    pub cash_account_id: Uuid,
    pub transaction_date: NaiveDate,
    pub allocations: &'a [PayrollFundAllocationInput],
    pub recovery_code: Option<&'a str>,
    pub actor_id: Uuid,
}

pub(super) struct PostedPayrollTx {
    pub posted_net_before: i64,
    pub delta_net: i64,
    pub posted_net_after: i64,
    pub recovery_account_code: Option<String>,
    pub journal: PostedJournal,
}

struct LoadedTxContext {
    posted_entries: Vec<PostedIntegrationJournalRef>,
    cash_account: Option<CashAccountRow>,
    funds_by_id: HashMap<Uuid, FundRow>,
    categories: Vec<CategoryRow>,
}

pub(super) async fn post_payroll_in_tx(
    state: &FinanceState,
    params: PostPayrollTxParams<'_>,
) -> Result<PostedPayrollTx, AppError> {
    let mut tx = state.pool.begin().await?;
    let ctx = lock_and_load_tx(&mut tx, &params).await?;
    let validated = validate_payroll_delta_and_funds(
        params.target_run,
        &ctx.posted_entries,
        params.allocations,
        ctx.cash_account,
        &ctx.funds_by_id,
    )?;
    let is_negative = validated.delta_net < 0;
    let (contra_account, line_allocations) = resolve_contra_and_categories_tx(
        &mut tx,
        is_negative,
        params.recovery_code,
        &validated.resolved_allocations,
        &ctx.categories,
    )
    .await?;

    let journal = post_payroll_journal_tx(
        &mut tx,
        &params,
        &validated,
        contra_account.id,
        &line_allocations,
    )
    .await?;
    tx.commit().await?;

    let posted_net_after = validated
        .posted_net_before
        .checked_add(validated.delta_net)
        .ok_or_else(|| AppError::internal("payroll postedNetAfter overflow"))?;
    Ok(PostedPayrollTx {
        posted_net_before: validated.posted_net_before,
        delta_net: validated.delta_net,
        posted_net_after,
        recovery_account_code: is_negative.then_some(contra_account.code),
        journal,
    })
}

async fn lock_and_load_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: &PostPayrollTxParams<'_>,
) -> Result<LoadedTxContext, AppError> {
    let fund_ids: Vec<Uuid> = params.allocations.iter().map(|a| a.fund_id).collect();
    let lock = payroll_period_lock_key(params.target_run.year, params.target_run.month);
    acquire_advisory_locks_tx(tx, &[lock]).await?;
    let posted_entries = find_posted_by_source_refs(
        &mut **tx,
        JournalSourceType::PayrollImport,
        params.same_period_refs,
    )
    .await?;
    let cash_account = find_cash_account_by_id_tx(&mut **tx, params.cash_account_id).await?;
    let funds_by_id = find_funds_by_ids_tx(&mut **tx, &fund_ids)
        .await?
        .into_iter()
        .map(|fund| (fund.id, fund))
        .collect();
    let categories = list_active_categories_by_fund_ids_tx(&mut **tx, &fund_ids).await?;
    Ok(LoadedTxContext {
        posted_entries,
        cash_account,
        funds_by_id,
        categories,
    })
}

async fn resolve_contra_and_categories_tx(
    tx: &mut Transaction<'_, Postgres>,
    is_negative: bool,
    recovery_code: Option<&str>,
    resolved_allocations: &[ResolvedPayrollFundAllocation],
    categories: &[CategoryRow],
) -> Result<(AccountRow, Vec<PayrollLineAllocation>), AppError> {
    if !is_negative && recovery_code.is_some() {
        return Err(AppError::bad_request_code(
            "INVALID_PAYROLL_ALLOCATION",
            "recoveryAccountCode hanya diperbolehkan saat deltaNet payroll bernilai negatif",
        ));
    }
    let contra_code = if is_negative {
        recovery_code.unwrap_or(PAYROLL_EXPENSE_COA_CODE)
    } else {
        PAYROLL_EXPENSE_COA_CODE
    };
    let account_row = find_account_by_code_tx(&mut **tx, contra_code).await?;
    let contra_account = validate_payroll_contra_account(account_row, contra_code, is_negative)?;
    let line_allocations =
        resolve_payroll_line_allocations(resolved_allocations, categories, &contra_account)?;
    Ok((contra_account, line_allocations))
}

async fn post_payroll_journal_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: &PostPayrollTxParams<'_>,
    validated: &ValidatedPayrollPost,
    contra_account_id: Uuid,
    line_allocations: &[PayrollLineAllocation],
) -> Result<PostedJournal, AppError> {
    let is_negative = validated.delta_net < 0;
    let lines = build_payroll_import_journal_lines(
        params.target_run,
        validated.delta_net,
        validated.cash_account.coa_account_id,
        contra_account_id,
        line_allocations,
    );
    let (doc_prefix, check_balances) = if is_negative {
        (DocPrefix::Km, BalanceCheckMode::None)
    } else {
        (DocPrefix::Kk, BalanceCheckMode::Auto)
    };
    post_journal_tx(
        tx,
        PostJournalInput {
            entry_date: params.transaction_date,
            description: build_payroll_journal_description(params.target_run, is_negative),
            source_type: JournalSourceType::PayrollImport,
            source_id: Some(params.target_run.id),
            source_ref: Some(payroll_source_ref(params.target_run.id)),
            created_by: params.actor_id,
            entry_number: None,
            doc_prefix: Some(doc_prefix),
            lines,
            check_balances,
        },
    )
    .await
    .map_err(|err| {
        map_duplicate_source_ref(
            err,
            format!(
                "Payroll run {} sudah diimpor sebelumnya",
                params.target_run.id
            ),
        )
    })
}
