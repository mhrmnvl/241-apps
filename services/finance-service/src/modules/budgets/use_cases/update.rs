use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::{to_write_lines, validate_and_normalize_lines_tx, write_budget_audit};
use crate::modules::budgets::domain::{
    BudgetLineDraftInput, BudgetPlanRecord, assert_budget_draft_status, assert_budget_line_inputs,
    assert_valid_date_range, normalize_plan_name,
};
use crate::modules::budgets::dto::{BudgetPlanDto, UpdateBudgetPlanRequest};
use crate::modules::budgets::repo::{UpdateBudgetPlanRepoInput, plan_repo, plan_writer};
use crate::modules::ledger::acquire_advisory_locks_tx;
use crate::shared::lock_keys::budget_year_lock_key;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    id: Uuid,
    input: UpdateBudgetPlanRequest,
    actor_id: Uuid,
) -> Result<BudgetPlanDto, AppError> {
    let normalized_name = input.name.as_deref().map(normalize_plan_name).transpose()?;
    let draft_lines: Option<Vec<BudgetLineDraftInput>> = input
        .lines
        .map(|lines| lines.into_iter().map(Into::into).collect());
    if let Some(lines) = &draft_lines {
        assert_budget_line_inputs(lines)?;
    }

    let updated = apply_update_tx(
        state,
        id,
        normalized_name,
        input.start_date,
        input.end_date,
        draft_lines,
    )
    .await?;

    write_budget_audit(
        state,
        actor_id,
        "finance-budgets.manage",
        updated.id,
        json!({
            "academicYearId": updated.academic_year_id,
            "version": updated.version,
            "name": updated.name,
            "startDate": updated.start_date.to_string(),
            "endDate": updated.end_date.to_string(),
            "lineCount": updated.lines.len(),
        }),
    )
    .await;

    Ok(BudgetPlanDto::from(updated))
}

async fn apply_update_tx(
    state: &FinanceState,
    id: Uuid,
    normalized_name: Option<String>,
    start_date: Option<jiff::civil::Date>,
    end_date: Option<jiff::civil::Date>,
    draft_lines: Option<Vec<BudgetLineDraftInput>>,
) -> Result<BudgetPlanRecord, AppError> {
    let mut tx = state.pool.begin().await?;
    let Some(academic_year_id) = plan_repo::find_academic_year_id_tx(&mut *tx, id).await? else {
        return Err(AppError::not_found("Rencana anggaran tidak ditemukan"));
    };
    acquire_advisory_locks_tx(&mut tx, &[budget_year_lock_key(academic_year_id)]).await?;

    let Some(existing) = plan_repo::find_by_id_tx(&mut tx, id).await? else {
        return Err(AppError::not_found("Rencana anggaran tidak ditemukan"));
    };
    assert_budget_draft_status(existing.status)?;

    let next_start = start_date.unwrap_or(existing.start_date);
    let next_end = end_date.unwrap_or(existing.end_date);
    assert_valid_date_range(next_start, next_end)?;

    let write_lines = match draft_lines {
        Some(lines) => Some(to_write_lines(
            validate_and_normalize_lines_tx(&mut tx, &lines).await?,
        )),
        None => None,
    };

    let updated = plan_writer::update_draft_tx(
        &mut tx,
        id,
        &UpdateBudgetPlanRepoInput {
            name: normalized_name.unwrap_or(existing.name),
            start_date: next_start,
            end_date: next_end,
            lines: write_lines,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(updated)
}
