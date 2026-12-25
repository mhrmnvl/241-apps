use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::{
    BudgetLineWriteInput, BudgetPlanDbRow, CreateBudgetPlanRepoInput, PLAN_SELECT_COLS,
    UpdateBudgetPlanRepoInput, load_plans_with_lines,
};
use crate::modules::budgets::domain::BudgetPlanRecord;

pub(in crate::modules::budgets) async fn insert_draft_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &CreateBudgetPlanRepoInput,
) -> Result<BudgetPlanRecord, AppError> {
    let sql = format!(
        "INSERT INTO budget_plans \
            (id, academic_year_id, name, start_date, end_date, version, status, created_by_id) \
         VALUES ($1, $2, $3, $4, $5, $6, 'DRAFT', $7) \
         RETURNING {PLAN_SELECT_COLS}"
    );
    let plan: BudgetPlanDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(input.id)
        .bind(input.academic_year_id)
        .bind(&input.name)
        .bind(jiff_sqlx::Date::from(input.start_date))
        .bind(jiff_sqlx::Date::from(input.end_date))
        .bind(input.version)
        .bind(input.created_by_id)
        .fetch_one(&mut **tx)
        .await?;

    insert_lines_tx(tx, plan.id, &input.lines).await?;
    let mut loaded = load_plans_with_lines(&mut **tx, vec![plan]).await?;
    loaded
        .pop()
        .ok_or_else(|| AppError::internal("inserted budget plan missing"))
}

pub(in crate::modules::budgets) async fn update_draft_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    input: &UpdateBudgetPlanRepoInput,
) -> Result<BudgetPlanRecord, AppError> {
    let sql = format!(
        "UPDATE budget_plans \
         SET name = $2, start_date = $3, end_date = $4, updated_at = NOW() \
         WHERE id = $1 \
         RETURNING {PLAN_SELECT_COLS}"
    );
    let plan: BudgetPlanDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(&input.name)
        .bind(jiff_sqlx::Date::from(input.start_date))
        .bind(jiff_sqlx::Date::from(input.end_date))
        .fetch_one(&mut **tx)
        .await?;

    if let Some(lines) = &input.lines {
        sqlx::query("DELETE FROM budget_lines WHERE budget_plan_id = $1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        insert_lines_tx(tx, id, lines).await?;
    }

    let mut loaded = load_plans_with_lines(&mut **tx, vec![plan]).await?;
    loaded
        .pop()
        .ok_or_else(|| AppError::internal("updated budget plan missing"))
}

pub(in crate::modules::budgets) async fn supersede_approved_for_year_tx(
    tx: &mut Transaction<'_, Postgres>,
    academic_year_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE budget_plans \
         SET status = 'SUPERSEDED', updated_at = NOW() \
         WHERE academic_year_id = $1 AND status = 'APPROVED'",
    )
    .bind(academic_year_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(in crate::modules::budgets) async fn mark_approved_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    approved_by_id: Uuid,
    approved_at: Timestamp,
) -> Result<BudgetPlanRecord, AppError> {
    let sql = format!(
        "UPDATE budget_plans \
         SET status = 'APPROVED', approved_by_id = $2, approved_at = $3, updated_at = NOW() \
         WHERE id = $1 \
         RETURNING {PLAN_SELECT_COLS}"
    );
    let plan: BudgetPlanDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(approved_by_id)
        .bind(jiff_sqlx::Timestamp::from(approved_at))
        .fetch_one(&mut **tx)
        .await?;
    let mut loaded = load_plans_with_lines(&mut **tx, vec![plan]).await?;
    loaded
        .pop()
        .ok_or_else(|| AppError::internal("approved budget plan missing"))
}

async fn insert_lines_tx(
    tx: &mut Transaction<'_, Postgres>,
    plan_id: Uuid,
    lines: &[BudgetLineWriteInput],
) -> Result<(), AppError> {
    for line in lines {
        sqlx::query(
            "INSERT INTO budget_lines \
                (id, budget_plan_id, fund_id, category_id, planned_amount, note) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(line.id)
        .bind(plan_id)
        .bind(line.fund_id)
        .bind(line.category_id)
        .bind(line.planned_amount)
        .bind(line.note.as_deref())
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}
