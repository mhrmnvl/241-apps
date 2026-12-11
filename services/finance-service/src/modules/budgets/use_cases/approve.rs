use jiff::Timestamp;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::write_budget_audit;
use crate::modules::budgets::domain::assert_approvable_budget_plan;
use crate::modules::budgets::dto::BudgetPlanDto;
use crate::modules::budgets::repo::{plan_repo, plan_writer};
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

    let Some(plan) = plan_repo::find_by_id_tx(&mut tx, id).await? else {
        return Err(AppError::not_found("Rencana anggaran tidak ditemukan"));
    };
    assert_approvable_budget_plan(&plan)?;

    plan_writer::supersede_approved_for_year_tx(&mut tx, plan.academic_year_id).await?;
    let approved =
        plan_writer::mark_approved_tx(&mut tx, plan.id, actor_id, Timestamp::now()).await?;
    tx.commit().await?;

    write_budget_audit(
        state,
        actor_id,
        "finance-budgets.approve",
        approved.id,
        json!({
            "academicYearId": approved.academic_year_id,
            "version": approved.version,
            "name": approved.name,
            "startDate": approved.start_date.to_string(),
            "endDate": approved.end_date.to_string(),
        }),
    )
    .await;

    Ok(BudgetPlanDto::from(approved))
}
