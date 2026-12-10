use chrono::NaiveDate;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::post_payroll_tx::{PostPayrollTxParams, PostedPayrollTx, post_payroll_in_tx};
use super::write_integration_audit;
use crate::modules::integrations::domain::PostPayrollRunResult;
use crate::modules::integrations::domain::payroll::{
    PayrollFundAllocationInput, normalize_recovery_account_code, payroll_source_ref,
    validate_payroll_allocation_inputs, validate_payroll_post_target,
};
use crate::modules::integrations::dto::{PostPayrollRunRequest, PostPayrollRunResponseDto};
use crate::platform::payroll_runs::{PayrollRunRef, PayrollRunsQuery};
use crate::state::FinanceState;

pub(in crate::modules::integrations) async fn execute(
    state: &FinanceState,
    req: PostPayrollRunRequest,
    actor_id: Uuid,
) -> Result<PostPayrollRunResponseDto, AppError> {
    let allocations: Vec<PayrollFundAllocationInput> = req
        .allocations
        .iter()
        .map(|alloc| PayrollFundAllocationInput {
            fund_id: alloc.fund_id,
            amount: alloc.amount,
        })
        .collect();
    validate_payroll_allocation_inputs(&allocations)?;
    let recovery_code = normalize_recovery_account_code(req.recovery_account_code.as_deref())?;

    let all_runs = state
        .payroll_runs
        .list_runs(&PayrollRunsQuery::default())
        .await?;
    let (target_run, same_period_runs) =
        validate_payroll_post_target(&all_runs, req.payroll_run_id)?;
    let same_period_refs: Vec<String> = same_period_runs
        .iter()
        .map(|run| payroll_source_ref(run.id))
        .collect();

    let posted = post_payroll_in_tx(
        state,
        PostPayrollTxParams {
            target_run,
            same_period_refs: &same_period_refs,
            cash_account_id: req.cash_account_id,
            transaction_date: req.transaction_date,
            allocations: &allocations,
            recovery_code: recovery_code.as_deref(),
            actor_id,
        },
    )
    .await?;

    audit_payroll_post(state, actor_id, target_run, req.transaction_date, &posted).await;
    Ok(PostPayrollRunResponseDto::from(PostPayrollRunResult {
        payroll_run_id: target_run.id,
        year: target_run.year,
        month: target_run.month,
        kind: target_run.kind,
        sequence: target_run.sequence,
        posted_net_before: posted.posted_net_before,
        delta_net: posted.delta_net,
        posted_net_after: posted.posted_net_after,
        journal: posted.journal,
    }))
}

async fn audit_payroll_post(
    state: &FinanceState,
    actor_id: Uuid,
    target_run: &PayrollRunRef,
    transaction_date: NaiveDate,
    posted: &PostedPayrollTx,
) {
    write_integration_audit(
        state,
        actor_id,
        Some(posted.journal.id),
        json!({
            "type": "PAYROLL_IMPORT",
            "payrollRunId": target_run.id,
            "year": target_run.year,
            "month": target_run.month,
            "kind": target_run.kind,
            "sequence": target_run.sequence,
            "postedNetBefore": posted.posted_net_before,
            "deltaNet": posted.delta_net,
            "postedNetAfter": posted.posted_net_after,
            "recoveryAccountCode": posted.recovery_account_code,
            "journalEntryId": posted.journal.id,
            "entryNumber": posted.journal.entry_number,
            "transactionDate": transaction_date.to_string(),
        }),
    )
    .await;
}
