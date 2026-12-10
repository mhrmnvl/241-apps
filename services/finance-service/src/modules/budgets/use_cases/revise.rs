use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::write_budget_audit;
use crate::modules::budgets::domain::{BudgetLineRecord, assert_revisable_budget_plan};
use crate::modules::budgets::dto::BudgetPlanDto;
use crate::modules::budgets::repo::{
    BudgetLineWriteInput, CreateBudgetPlanRepoInput, plan_repo, plan_writer,
};
use crate::modules::ledger::acquire_advisory_locks_tx;
use crate::shared::lock_keys::budget_year_lock_key;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    id: Uuid,
    actor_id: Uuid,
) -> Result<BudgetPlanDto, AppError> {
    let mut tx = state.pool.begin().await?;
    let Some(academic_year_id) = plan_repo::find_academic_year_id_tx(&mut *tx, id).await? else {
        return Err(AppError::not_found("Rencana anggaran tidak ditemukan"));
    };
    acquire_advisory_locks_tx(&mut tx, &[budget_year_lock_key(academic_year_id)]).await?;

    let Some(source) = plan_repo::find_by_id_tx(&mut tx, id).await? else {
        return Err(AppError::not_found("Rencana anggaran tidak ditemukan"));
    };
    assert_revisable_budget_plan(&source)?;

    let max_version = plan_repo::find_max_version_tx(&mut *tx, source.academic_year_id).await?;
    let revised = plan_writer::insert_draft_tx(
        &mut tx,
        &CreateBudgetPlanRepoInput {
            id: Uuid::new_v4(),
            academic_year_id: source.academic_year_id,
            name: source.name,
            start_date: source.start_date,
            end_date: source.end_date,
            version: max_version + 1,
            created_by: actor_id,
            lines: clone_lines(source.lines),
        },
    )
    .await?;
    tx.commit().await?;

    write_budget_audit(
        state,
        actor_id,
        "finance-budgets.manage",
        revised.id,
        json!({
            "sourcePlanId": source.id,
            "academicYearId": revised.academic_year_id,
            "version": revised.version,
            "name": revised.name,
            "startDate": revised.start_date.to_string(),
            "endDate": revised.end_date.to_string(),
        }),
    )
    .await;

    Ok(BudgetPlanDto::from(revised))
}

fn clone_lines(lines: Vec<BudgetLineRecord>) -> Vec<BudgetLineWriteInput> {
    lines
        .into_iter()
        .map(|line| BudgetLineWriteInput {
            id: Uuid::new_v4(),
            fund_id: line.fund_id,
            category_id: line.category_id,
            planned_amount: line.planned_amount,
            note: line.note,
        })
        .collect()
}
