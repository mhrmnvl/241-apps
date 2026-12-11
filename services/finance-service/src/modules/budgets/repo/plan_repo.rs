use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{PgExecutor, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{
    BudgetLineAmountRow, BudgetPlanDbRow, CoveringPlanRow, ListBudgetPlansFilter, PLAN_SELECT_COLS,
    load_plans_with_lines,
};
use crate::modules::budgets::domain::BudgetPlanRecord;
use crate::shared::enums::BudgetPlanStatus;

pub(in crate::modules::budgets) async fn find_all(
    pool: &PgPool,
    filter: &ListBudgetPlansFilter,
) -> Result<Vec<BudgetPlanRecord>, AppError> {
    let sql = format!(
        "SELECT {PLAN_SELECT_COLS} FROM budget_plans \
         WHERE ($1::uuid IS NULL OR academic_year_id = $1) \
           AND ($2::text IS NULL OR status = $2) \
         ORDER BY start_date DESC, version DESC, id ASC"
    );
    let rows: Vec<BudgetPlanDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(filter.academic_year_id)
        .bind(filter.status.map(BudgetPlanStatus::as_str))
        .fetch_all(pool)
        .await?;
    load_plans_with_lines(pool, rows).await
}

pub(in crate::modules::budgets) async fn find_by_id_pool(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<BudgetPlanRecord>, AppError> {
    let sql = format!("SELECT {PLAN_SELECT_COLS} FROM budget_plans WHERE id = $1");
    let row: Option<BudgetPlanDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    let Some(plan) = row else {
        return Ok(None);
    };
    let mut loaded = load_plans_with_lines(pool, vec![plan]).await?;
    Ok(loaded.pop())
}

pub(in crate::modules::budgets) async fn find_by_id_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<BudgetPlanRecord>, AppError> {
    let sql = format!("SELECT {PLAN_SELECT_COLS} FROM budget_plans WHERE id = $1");
    let row: Option<BudgetPlanDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    let Some(plan) = row else {
        return Ok(None);
    };
    let mut loaded = load_plans_with_lines(&mut **tx, vec![plan]).await?;
    Ok(loaded.pop())
}

pub(in crate::modules::budgets) async fn find_academic_year_id_tx<'e, E>(
    executor: E,
    id: Uuid,
) -> Result<Option<Uuid>, AppError>
where
    E: PgExecutor<'e>,
{
    let row: Option<Uuid> =
        sqlx::query_scalar("SELECT academic_year_id FROM budget_plans WHERE id = $1")
            .bind(id)
            .fetch_optional(executor)
            .await?;
    Ok(row)
}

pub(in crate::modules::budgets) async fn find_max_version_tx<'e, E>(
    executor: E,
    academic_year_id: Uuid,
) -> Result<i32, AppError>
where
    E: PgExecutor<'e>,
{
    let max_version: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(version), 0) FROM budget_plans WHERE academic_year_id = $1",
    )
    .bind(academic_year_id)
    .fetch_one(executor)
    .await?;
    Ok(max_version)
}

pub(in crate::modules::budgets) async fn find_active_approved_plan(
    pool: &PgPool,
    as_of_date: Date,
) -> Result<Option<BudgetPlanRecord>, AppError> {
    let sql = format!(
        "SELECT {PLAN_SELECT_COLS} FROM budget_plans \
         WHERE status = 'APPROVED' AND start_date <= $1 AND end_date >= $1 \
         ORDER BY start_date DESC, approved_at DESC NULLS LAST, version DESC, id ASC \
         LIMIT 1"
    );
    let row: Option<BudgetPlanDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Date::from(as_of_date))
        .fetch_optional(pool)
        .await?;
    let Some(plan) = row else {
        return Ok(None);
    };
    let mut loaded = load_plans_with_lines(pool, vec![plan]).await?;
    Ok(loaded.pop())
}

pub(in crate::modules::budgets) async fn find_covering_plan_and_line_tx(
    tx: &mut Transaction<'_, Postgres>,
    date: Date,
    fund_id: Uuid,
    category_id: Uuid,
) -> Result<Option<(CoveringPlanRow, Option<BudgetLineAmountRow>)>, AppError> {
    let plan: Option<CoveringPlanRow> = sqlx::query_as(
        "SELECT id, start_date, end_date FROM budget_plans \
         WHERE status = 'APPROVED' AND start_date <= $1 AND end_date >= $1 \
         ORDER BY start_date DESC, approved_at DESC NULLS LAST, version DESC, id ASC \
         LIMIT 1",
    )
    .bind(jiff_sqlx::Date::from(date))
    .fetch_optional(&mut **tx)
    .await?;
    let Some(plan) = plan else {
        return Ok(None);
    };
    let line: Option<BudgetLineAmountRow> = sqlx::query_as(
        "SELECT id, planned_amount FROM budget_lines \
         WHERE budget_plan_id = $1 AND fund_id = $2 AND category_id = $3",
    )
    .bind(plan.id)
    .bind(fund_id)
    .bind(category_id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(Some((plan, line)))
}
