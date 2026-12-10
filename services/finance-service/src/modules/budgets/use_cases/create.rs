use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::{to_write_lines, validate_and_normalize_lines_tx, write_budget_audit};
use crate::modules::budgets::domain::{
    BudgetLineDraftInput, assert_budget_line_inputs, assert_valid_date_range, normalize_plan_name,
};
use crate::modules::budgets::dto::{BudgetPlanDto, CreateBudgetPlanRequest};
use crate::modules::budgets::repo::{CreateBudgetPlanRepoInput, plan_repo, plan_writer};
use crate::modules::ledger::acquire_advisory_locks_tx;
use crate::shared::lock_keys::budget_year_lock_key;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    input: CreateBudgetPlanRequest,
    actor_id: Uuid,
) -> Result<BudgetPlanDto, AppError> {
    let name = normalize_plan_name(&input.name)?;
    assert_valid_date_range(input.start_date, input.end_date)?;
    let draft_lines: Vec<BudgetLineDraftInput> = input.lines.into_iter().map(Into::into).collect();
    assert_budget_line_inputs(&draft_lines)?;

    let academic_years = state.academic_lookup.list_academic_years().await?;
    if !academic_years
        .iter()
        .any(|y| y.id == input.academic_year_id)
    {
        return Err(AppError::not_found("Tahun ajaran tidak ditemukan"));
    }

    let mut tx = state.pool.begin().await?;
    acquire_advisory_locks_tx(&mut tx, &[budget_year_lock_key(input.academic_year_id)]).await?;
    let normalized_lines = validate_and_normalize_lines_tx(&mut tx, &draft_lines).await?;
    let max_version = plan_repo::find_max_version_tx(&mut *tx, input.academic_year_id).await?;
    let created = plan_writer::insert_draft_tx(
        &mut tx,
        &CreateBudgetPlanRepoInput {
            id: Uuid::new_v4(),
            academic_year_id: input.academic_year_id,
            name,
            start_date: input.start_date,
            end_date: input.end_date,
            version: max_version + 1,
            created_by: actor_id,
            lines: to_write_lines(normalized_lines),
        },
    )
    .await?;
    tx.commit().await?;

    write_budget_audit(
        state,
        actor_id,
        "finance-budgets.manage",
        created.id,
        json!({
            "academicYearId": created.academic_year_id,
            "version": created.version,
            "name": created.name,
            "startDate": created.start_date.to_string(),
            "endDate": created.end_date.to_string(),
            "lineCount": created.lines.len(),
        }),
    )
    .await;

    Ok(BudgetPlanDto::from(created))
}
