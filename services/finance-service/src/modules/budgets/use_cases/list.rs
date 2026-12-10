use platform_core::error::AppError;

use crate::modules::budgets::dto::{BudgetPlanDto, ListBudgetPlansQuery};
use crate::modules::budgets::repo::{ListBudgetPlansFilter, plan_repo};
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    query: ListBudgetPlansQuery,
) -> Result<Vec<BudgetPlanDto>, AppError> {
    let filter = ListBudgetPlansFilter {
        academic_year_id: query.academic_year_id,
        status: query.status,
    };
    let plans = plan_repo::find_all(&state.pool, &filter).await?;
    Ok(plans.into_iter().map(BudgetPlanDto::from).collect())
}
