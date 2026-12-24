mod mappers;

use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::dashboard::domain::PayerGroup;
use crate::shared::enums::{CashAccountType, FundKind, FundRestriction};

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardQuery {
    pub year: Option<i32>,
    pub months: Option<i32>,
    pub date: Option<Date>,
    pub academic_year_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardCashAccountDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    #[serde(rename = "type")]
    pub account_type: CashAccountType,
    pub is_default: bool,
    pub is_active: bool,
    pub balance: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardFundDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub restriction: FundRestriction,
    pub kind: FundKind,
    pub is_active: bool,
    pub cash_balance: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardMonthlyPointDto {
    pub month: String,
    pub year: i32,
    pub month_number: u32,
    pub inflow: i64,
    pub outflow: i64,
    pub net: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardDailyReceiptsDto {
    pub date: Date,
    pub spp: i64,
    pub ppdb: i64,
    pub savings: i64,
    pub other: i64,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardClassActivityRecapDto {
    pub payer_group: PayerGroup,
    pub class_label: Option<String>,
    pub grade_level: Option<i32>,
    pub fee_type_id: Uuid,
    pub fee_type_code: String,
    pub fee_type_name: String,
    pub fund_code: String,
    pub billed_amount: i64,
    pub paid_amount: i64,
    pub remaining_amount: i64,
    pub progress_percent: f64,
    pub payer_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardResponseDto {
    pub total_cash_balance: i64,
    pub total_fund_cash_balance: i64,
    pub pending_approval_count: i64,
    pub total_receivables: i64,
    pub overdue_receivables: i64,
    pub active_student_receivables: i64,
    pub alumni_receivables: i64,
    pub alumni_receivable_count: usize,
    pub resolved_academic_year_id: Option<Uuid>,
    pub total_savings_liability: i64,
    pub active_budget_absorption_percent: Option<f64>,
    pub over_budget_categories_count: i64,
    pub daily_receipts: DashboardDailyReceiptsDto,
    pub activity_recaps_by_class: Vec<DashboardClassActivityRecapDto>,
    pub cash_accounts: Vec<DashboardCashAccountDto>,
    pub funds: Vec<DashboardFundDto>,
    pub monthly_series: Vec<DashboardMonthlyPointDto>,
}
