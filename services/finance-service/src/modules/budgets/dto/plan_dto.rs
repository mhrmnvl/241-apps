use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::actor_names;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::budgets::domain::{BudgetLineDraftInput, BudgetLineRecord, BudgetPlanRecord};
use crate::shared::enums::{BudgetPlanStatus, CategoryDirection};

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ListBudgetPlansQuery {
    pub academic_year_id: Option<Uuid>,
    pub status: Option<BudgetPlanStatus>,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BudgetLineInputDto {
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub planned_amount: i64,
    #[serde(default)]
    pub note: Option<String>,
}

actor_names!(BudgetPlanDto { approved_by_id => approved_by_name, created_by_id => created_by_name });

impl From<BudgetLineInputDto> for BudgetLineDraftInput {
    fn from(dto: BudgetLineInputDto) -> Self {
        Self {
            fund_id: dto.fund_id,
            category_id: dto.category_id,
            planned_amount: dto.planned_amount,
            note: dto.note,
        }
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateBudgetPlanRequest {
    pub academic_year_id: Uuid,
    pub name: String,
    pub start_date: Date,
    pub end_date: Date,
    pub lines: Vec<BudgetLineInputDto>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBudgetPlanRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub start_date: Option<Date>,
    #[serde(default)]
    pub end_date: Option<Date>,
    #[serde(default)]
    pub lines: Option<Vec<BudgetLineInputDto>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BudgetLineDto {
    pub id: Uuid,
    pub budget_plan_id: Uuid,
    pub fund_id: Uuid,
    pub fund_code: String,
    pub fund_name: String,
    pub category_id: Uuid,
    pub category_code: String,
    pub category_name: String,
    pub direction: CategoryDirection,
    pub planned_amount: i64,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl From<BudgetLineRecord> for BudgetLineDto {
    fn from(line: BudgetLineRecord) -> Self {
        Self {
            id: line.id,
            budget_plan_id: line.budget_plan_id,
            fund_id: line.fund_id,
            fund_code: line.fund_code,
            fund_name: line.fund_name,
            category_id: line.category_id,
            category_code: line.category_code,
            category_name: line.category_name,
            direction: line.category_direction,
            planned_amount: line.planned_amount,
            note: line.note,
            created_at: line.created_at,
            updated_at: line.updated_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BudgetPlanDto {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub name: String,
    pub start_date: Date,
    pub end_date: Date,
    pub version: i32,
    pub status: BudgetPlanStatus,
    pub approved_by_id: Option<Uuid>,
    pub approved_by_name: Option<String>,
    pub approved_at: Option<Timestamp>,
    pub created_by_id: Option<Uuid>,
    pub created_by_name: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub total_planned_inflow: i64,
    pub total_planned_outflow: i64,
    pub lines: Vec<BudgetLineDto>,
}

impl From<BudgetPlanRecord> for BudgetPlanDto {
    fn from(plan: BudgetPlanRecord) -> Self {
        let total_planned_inflow = plan
            .lines
            .iter()
            .filter(|line| line.category_direction == CategoryDirection::Inflow)
            .fold(0_i64, |acc, line| acc.saturating_add(line.planned_amount));
        let total_planned_outflow = plan
            .lines
            .iter()
            .filter(|line| line.category_direction == CategoryDirection::Outflow)
            .fold(0_i64, |acc, line| acc.saturating_add(line.planned_amount));
        Self {
            id: plan.id,
            academic_year_id: plan.academic_year_id,
            name: plan.name,
            start_date: plan.start_date,
            end_date: plan.end_date,
            version: plan.version,
            status: plan.status,
            approved_by_id: plan.approved_by_id,
            approved_by_name: None,
            approved_at: plan.approved_at,
            created_by_id: plan.created_by_id,
            created_by_name: None,
            created_at: plan.created_at,
            updated_at: plan.updated_at,
            total_planned_inflow,
            total_planned_outflow,
            lines: plan.lines.into_iter().map(BudgetLineDto::from).collect(),
        }
    }
}
