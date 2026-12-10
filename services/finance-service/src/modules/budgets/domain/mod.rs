mod policy;
mod realization;

use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

pub use policy::{
    MAX_LINE_NOTE_LEN, MAX_PLAN_NAME_LEN, assert_approvable_budget_plan,
    assert_budget_draft_status, assert_budget_line_inputs, assert_revisable_budget_plan,
    assert_valid_date_range, normalize_budget_note, normalize_plan_name,
    validate_resolved_budget_lines,
};
pub use realization::{build_budget_realization_report, summarize_active_budget_outflows};

use crate::shared::enums::{BudgetPlanStatus, CategoryDirection, FundKind, FundRestriction};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetLineRecord {
    pub id: Uuid,
    pub budget_plan_id: Uuid,
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub planned_amount: i64,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub fund_code: String,
    pub fund_name: String,
    pub fund_kind: FundKind,
    pub fund_restriction: FundRestriction,
    pub category_code: String,
    pub category_name: String,
    pub category_direction: CategoryDirection,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetPlanRecord {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub name: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub version: i32,
    pub status: BudgetPlanStatus,
    pub approved_by: Option<Uuid>,
    pub approved_at: Option<DateTime<Utc>>,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub lines: Vec<BudgetLineRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashRealizationAggregateRow {
    pub fund_id: Uuid,
    pub fund_code: String,
    pub fund_name: String,
    pub fund_kind: FundKind,
    pub fund_restriction: FundRestriction,
    pub category_id: Uuid,
    pub category_code: String,
    pub category_name: String,
    pub category_direction: CategoryDirection,
    pub inflow_realized: i64,
    pub outflow_realized: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BudgetRealizationLine {
    pub line_id: Option<Uuid>,
    pub fund_id: Uuid,
    pub fund_code: String,
    pub fund_name: String,
    pub category_id: Uuid,
    pub category_code: String,
    pub category_name: String,
    pub direction: CategoryDirection,
    pub planned_amount: i64,
    pub realized_amount: i64,
    pub remaining_amount: i64,
    pub absorption_percent: Option<f64>,
    pub is_over_budget: bool,
    pub is_budgeted: bool,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BudgetRealizationTotals {
    pub planned_inflow: i64,
    pub realized_inflow: i64,
    pub unbudgeted_inflow: i64,
    pub total_inflow_realized: i64,
    pub inflow_realization_percent: Option<f64>,
    pub planned_outflow: i64,
    pub realized_outflow: i64,
    pub unbudgeted_outflow: i64,
    pub total_outflow_realized: i64,
    pub outflow_absorption_percent: Option<f64>,
    pub over_budget_categories_count: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BudgetRealizationReport {
    pub plan: BudgetPlanRecord,
    pub lines: Vec<BudgetRealizationLine>,
    pub unbudgeted_lines: Vec<BudgetRealizationLine>,
    pub totals: BudgetRealizationTotals,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetLineDraftInput {
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub planned_amount: i64,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedBudgetLineInput {
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub planned_amount: i64,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetCheckResult {
    pub has_active_budget: bool,
    pub budget_plan_id: Option<Uuid>,
    pub budget_line_id: Option<Uuid>,
    pub planned_amount: Option<i64>,
    pub realized_before: i64,
    pub projected_amount: i64,
    pub overage: i64,
    pub exceeded: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ActiveBudgetSummary {
    pub active_budget_plan_id: Option<Uuid>,
    pub active_budget_absorption_percent: Option<f64>,
    pub over_budget_categories_count: i64,
}
