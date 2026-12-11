use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::budgets::domain::{
    ActiveBudgetSummary, BudgetCheckResult, summarize_active_budget_outflows,
};
use crate::modules::budgets::repo::{plan_repo, realization_repo};
use crate::modules::ledger::acquire_advisory_locks_tx;
use crate::shared::lock_keys::budget_check_lock_key;

pub async fn check_outflow_tx(
    tx: &mut Transaction<'_, Postgres>,
    date: Date,
    fund_id: Uuid,
    category_id: Uuid,
    amount: i64,
) -> Result<BudgetCheckResult, AppError> {
    let Some((plan, maybe_line)) =
        plan_repo::find_covering_plan_and_line_tx(tx, date, fund_id, category_id).await?
    else {
        return Ok(unchecked_result(None, amount));
    };

    let Some(line) = maybe_line else {
        return Ok(unchecked_result(Some(plan.id), amount));
    };

    let lock_key = budget_check_lock_key(plan.id, fund_id, category_id);
    acquire_advisory_locks_tx(tx, &[lock_key]).await?;

    let realized_before = realization_repo::read_category_outflow_realized_tx(
        &mut **tx,
        plan.start_date.to_jiff(),
        plan.end_date.to_jiff(),
        fund_id,
        category_id,
    )
    .await?;
    let projected_amount = realized_before
        .checked_add(amount)
        .ok_or_else(|| AppError::bad_request("Nominal proyeksi realisasi melebihi batas"))?;
    let exceeded = projected_amount > line.planned_amount;
    let overage = if exceeded {
        projected_amount.saturating_sub(line.planned_amount)
    } else {
        0
    };

    Ok(BudgetCheckResult {
        has_active_budget: true,
        budget_plan_id: Some(plan.id),
        budget_line_id: Some(line.id),
        planned_amount: Some(line.planned_amount),
        realized_before,
        projected_amount,
        overage,
        exceeded,
    })
}

pub async fn get_active_budget_summary(
    pool: &PgPool,
    today: Date,
) -> Result<ActiveBudgetSummary, AppError> {
    let Some(plan) = plan_repo::find_active_approved_plan(pool, today).await? else {
        return Ok(ActiveBudgetSummary {
            active_budget_plan_id: None,
            active_budget_absorption_percent: None,
            over_budget_categories_count: 0,
        });
    };
    let aggregates =
        realization_repo::read_cash_realization(pool, plan.start_date, plan.end_date).await?;
    Ok(summarize_active_budget_outflows(plan, &aggregates))
}

fn unchecked_result(budget_plan_id: Option<Uuid>, amount: i64) -> BudgetCheckResult {
    BudgetCheckResult {
        has_active_budget: budget_plan_id.is_some(),
        budget_plan_id,
        budget_line_id: None,
        planned_amount: None,
        realized_before: 0,
        projected_amount: amount,
        overage: 0,
        exceeded: false,
    }
}
