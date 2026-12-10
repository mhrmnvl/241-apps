use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::budgets::domain::{BudgetRealizationReport, build_budget_realization_report};
use crate::modules::budgets::dto::BudgetRealizationDto;
use crate::modules::budgets::repo::{plan_repo, realization_repo};
use crate::state::FinanceState;

pub(super) async fn load_report(
    pool: &PgPool,
    id: Uuid,
) -> Result<BudgetRealizationReport, AppError> {
    let Some(plan) = plan_repo::find_by_id_pool(pool, id).await? else {
        return Err(AppError::not_found("Rencana anggaran tidak ditemukan"));
    };
    let aggregates =
        realization_repo::read_cash_realization(pool, plan.start_date, plan.end_date).await?;
    Ok(build_budget_realization_report(plan, &aggregates))
}

pub(crate) async fn execute(
    state: &FinanceState,
    id: Uuid,
) -> Result<BudgetRealizationDto, AppError> {
    let report = load_report(&state.pool, id).await?;
    Ok(BudgetRealizationDto::from(report))
}
