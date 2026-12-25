pub(super) mod plan_repo;
pub(super) mod plan_writer;
pub(super) mod realization_repo;

use std::collections::HashMap;

use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgExecutor};
use uuid::Uuid;

use super::domain::{BudgetLineRecord, BudgetPlanRecord};
use crate::shared::enums::{BudgetPlanStatus, CategoryDirection, FundKind, FundRestriction};

pub(super) const PLAN_SELECT_COLS: &str = "id, academic_year_id, name, start_date, end_date, \
    version, status, approved_by_id, approved_at, created_by_id, created_at, updated_at";

#[derive(Debug, Default)]
pub(super) struct ListBudgetPlansFilter {
    pub academic_year_id: Option<Uuid>,
    pub status: Option<BudgetPlanStatus>,
}

pub(super) struct BudgetLineWriteInput {
    pub id: Uuid,
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub planned_amount: i64,
    pub note: Option<String>,
}

pub(super) struct CreateBudgetPlanRepoInput {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub name: String,
    pub start_date: Date,
    pub end_date: Date,
    pub version: i32,
    pub created_by_id: Uuid,
    pub lines: Vec<BudgetLineWriteInput>,
}

pub(super) struct UpdateBudgetPlanRepoInput {
    pub name: String,
    pub start_date: Date,
    pub end_date: Date,
    pub lines: Option<Vec<BudgetLineWriteInput>>,
}

#[derive(FromRow)]
pub(super) struct CoveringPlanRow {
    pub id: Uuid,
    pub start_date: jiff_sqlx::Date,
    pub end_date: jiff_sqlx::Date,
}

#[derive(FromRow)]
pub(super) struct BudgetLineAmountRow {
    pub id: Uuid,
    pub planned_amount: i64,
}

#[derive(FromRow)]
pub(super) struct BudgetPlanDbRow {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub name: String,
    pub start_date: jiff_sqlx::Date,
    pub end_date: jiff_sqlx::Date,
    pub version: i32,
    pub status: String,
    pub approved_by_id: Option<Uuid>,
    pub approved_at: Option<jiff_sqlx::Timestamp>,
    pub created_by_id: Option<Uuid>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
pub(super) struct BudgetLineJoinedDbRow {
    id: Uuid,
    budget_plan_id: Uuid,
    fund_id: Uuid,
    category_id: Uuid,
    planned_amount: i64,
    note: Option<String>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
    fund_code: String,
    fund_name: String,
    fund_kind: String,
    fund_restriction: String,
    category_code: String,
    category_name: String,
    category_direction: String,
}

impl TryFrom<BudgetLineJoinedDbRow> for BudgetLineRecord {
    type Error = AppError;

    fn try_from(row: BudgetLineJoinedDbRow) -> Result<Self, Self::Error> {
        let fund_kind: FundKind = row
            .fund_kind
            .parse()
            .map_err(|err| AppError::internal(format!("invalid fund kind: {err}")))?;
        let fund_restriction: FundRestriction = row
            .fund_restriction
            .parse()
            .map_err(|err| AppError::internal(format!("invalid fund restriction: {err}")))?;
        let category_direction: CategoryDirection = row
            .category_direction
            .parse()
            .map_err(|err| AppError::internal(format!("invalid category direction: {err}")))?;
        Ok(Self {
            id: row.id,
            budget_plan_id: row.budget_plan_id,
            fund_id: row.fund_id,
            category_id: row.category_id,
            planned_amount: row.planned_amount,
            note: row.note,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
            fund_code: row.fund_code,
            fund_name: row.fund_name,
            fund_kind,
            fund_restriction,
            category_code: row.category_code,
            category_name: row.category_name,
            category_direction,
        })
    }
}

const PLAN_LINES_SQL: &str = "SELECT bl.id, bl.budget_plan_id, bl.fund_id, bl.category_id, \
    bl.planned_amount, bl.note, bl.created_at, bl.updated_at, \
    f.code AS fund_code, f.name AS fund_name, f.kind AS fund_kind, \
    f.restriction AS fund_restriction, \
    tc.code AS category_code, tc.name AS category_name, tc.direction AS category_direction \
    FROM budget_lines bl \
    JOIN funds f ON f.id = bl.fund_id \
    JOIN transaction_categories tc ON tc.id = bl.category_id \
    WHERE bl.budget_plan_id = ANY($1) \
    ORDER BY f.sort_order ASC, tc.direction ASC, tc.code ASC, bl.id ASC";

pub(super) async fn load_plans_with_lines<'e, E>(
    executor: E,
    plans: Vec<BudgetPlanDbRow>,
) -> Result<Vec<BudgetPlanRecord>, AppError>
where
    E: PgExecutor<'e>,
{
    if plans.is_empty() {
        return Ok(Vec::new());
    }
    let plan_ids: Vec<Uuid> = plans.iter().map(|plan| plan.id).collect();
    let line_rows: Vec<BudgetLineJoinedDbRow> = sqlx::query_as(PLAN_LINES_SQL)
        .bind(&plan_ids)
        .fetch_all(executor)
        .await?;

    let mut grouped: HashMap<Uuid, Vec<BudgetLineRecord>> = HashMap::with_capacity(plan_ids.len());
    for row in line_rows {
        let line = BudgetLineRecord::try_from(row)?;
        grouped.entry(line.budget_plan_id).or_default().push(line);
    }

    plans
        .into_iter()
        .map(|plan| {
            let lines = grouped.remove(&plan.id).unwrap_or_default();
            assemble_plan_record(plan, lines)
        })
        .collect()
}

fn assemble_plan_record(
    plan: BudgetPlanDbRow,
    lines: Vec<BudgetLineRecord>,
) -> Result<BudgetPlanRecord, AppError> {
    let status: BudgetPlanStatus = plan
        .status
        .parse()
        .map_err(|err| AppError::internal(format!("invalid budget plan status: {err}")))?;
    Ok(BudgetPlanRecord {
        id: plan.id,
        academic_year_id: plan.academic_year_id,
        name: plan.name,
        start_date: plan.start_date.to_jiff(),
        end_date: plan.end_date.to_jiff(),
        version: plan.version,
        status,
        approved_by_id: plan.approved_by_id,
        approved_at: plan.approved_at.map(jiff_sqlx::Timestamp::to_jiff),
        created_by_id: plan.created_by_id,
        created_at: plan.created_at.to_jiff(),
        updated_at: plan.updated_at.to_jiff(),
        lines,
    })
}
