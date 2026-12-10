use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::budgets::domain::{
    BudgetRealizationLine, BudgetRealizationReport, BudgetRealizationTotals,
};
use crate::shared::enums::{BudgetPlanStatus, CategoryDirection};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BudgetRealizationLineDto {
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

impl From<BudgetRealizationLine> for BudgetRealizationLineDto {
    fn from(line: BudgetRealizationLine) -> Self {
        Self {
            line_id: line.line_id,
            fund_id: line.fund_id,
            fund_code: line.fund_code,
            fund_name: line.fund_name,
            category_id: line.category_id,
            category_code: line.category_code,
            category_name: line.category_name,
            direction: line.direction,
            planned_amount: line.planned_amount,
            realized_amount: line.realized_amount,
            remaining_amount: line.remaining_amount,
            absorption_percent: line.absorption_percent,
            is_over_budget: line.is_over_budget,
            is_budgeted: line.is_budgeted,
            note: line.note,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BudgetRealizationTotalsDto {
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

impl From<BudgetRealizationTotals> for BudgetRealizationTotalsDto {
    fn from(totals: BudgetRealizationTotals) -> Self {
        Self {
            planned_inflow: totals.planned_inflow,
            realized_inflow: totals.realized_inflow,
            unbudgeted_inflow: totals.unbudgeted_inflow,
            total_inflow_realized: totals.total_inflow_realized,
            inflow_realization_percent: totals.inflow_realization_percent,
            planned_outflow: totals.planned_outflow,
            realized_outflow: totals.realized_outflow,
            unbudgeted_outflow: totals.unbudgeted_outflow,
            total_outflow_realized: totals.total_outflow_realized,
            outflow_absorption_percent: totals.outflow_absorption_percent,
            over_budget_categories_count: totals.over_budget_categories_count,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BudgetRealizationDto {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub name: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub version: i32,
    pub status: BudgetPlanStatus,
    pub lines: Vec<BudgetRealizationLineDto>,
    pub unbudgeted_lines: Vec<BudgetRealizationLineDto>,
    pub totals: BudgetRealizationTotalsDto,
}

impl From<BudgetRealizationReport> for BudgetRealizationDto {
    fn from(report: BudgetRealizationReport) -> Self {
        Self {
            id: report.plan.id,
            academic_year_id: report.plan.academic_year_id,
            name: report.plan.name,
            start_date: report.plan.start_date,
            end_date: report.plan.end_date,
            version: report.plan.version,
            status: report.plan.status,
            lines: report
                .lines
                .into_iter()
                .map(BudgetRealizationLineDto::from)
                .collect(),
            unbudgeted_lines: report
                .unbudgeted_lines
                .into_iter()
                .map(BudgetRealizationLineDto::from)
                .collect(),
            totals: BudgetRealizationTotalsDto::from(report.totals),
        }
    }
}
