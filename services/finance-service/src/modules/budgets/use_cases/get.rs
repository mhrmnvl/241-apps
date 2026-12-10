use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::budgets::dto::BudgetPlanDto;
use crate::modules::budgets::repo::plan_repo;
use crate::state::FinanceState;

pub(crate) async fn execute(state: &FinanceState, id: Uuid) -> Result<BudgetPlanDto, AppError> {
    let Some(plan) = plan_repo::find_by_id_pool(&state.pool, id).await? else {
        return Err(AppError::not_found("Rencana anggaran tidak ditemukan"));
    };
    Ok(BudgetPlanDto::from(plan))
}
