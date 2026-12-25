pub(crate) mod analytics;
pub(crate) mod class_recaps;
pub(crate) mod months;

use jiff::civil::Date;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub(crate) use analytics::{
    compute_daily_receipts, pick_target_semester, split_active_and_alumni_receivables,
};
pub(crate) use class_recaps::build_activity_recaps_by_class;
pub(crate) use months::{
    MonthSlot, build_month_window, build_monthly_series, build_year_month_window,
    month_slot_to_range,
};

use crate::shared::enums::{CashAccountType, FundKind, FundRestriction, PayerKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AcademicYearScope {
    All,
    Specific(Uuid),
    ActiveDefault,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ValidatedDashboardInput {
    pub year: Option<i32>,
    pub months: Option<i32>,
    pub date: Option<Date>,
    pub academic_year_scope: AcademicYearScope,
}

pub(crate) fn validate_dashboard_input(
    year: Option<i32>,
    months: Option<i32>,
    date: Option<Date>,
    academic_year_id: Option<&str>,
) -> Result<ValidatedDashboardInput, AppError> {
    if let Some(y) = year
        && !(2000..=2100).contains(&y)
    {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "year")
            .with("min", 2000)
            .with("max", 2100));
    }
    if let Some(m) = months
        && !(1..=24).contains(&m)
    {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "monthCount")
            .with("min", 1)
            .with("max", 24));
    }
    let academic_year_scope = parse_academic_year_scope(academic_year_id)?;
    Ok(ValidatedDashboardInput {
        year,
        months,
        date,
        academic_year_scope,
    })
}

fn parse_academic_year_scope(raw: Option<&str>) -> Result<AcademicYearScope, AppError> {
    let Some(value) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(AcademicYearScope::ActiveDefault);
    };
    if value.eq_ignore_ascii_case("ALL") {
        return Ok(AcademicYearScope::All);
    }
    let id = Uuid::parse_str(value).map_err(|_| AppError::bad_request("INVALID_FILTER"))?;
    Ok(AcademicYearScope::Specific(id))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DashboardCashAccountItem {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub account_type: CashAccountType,
    pub is_default: bool,
    pub is_active: bool,
    pub balance: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DashboardFundItem {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub restriction: FundRestriction,
    pub kind: FundKind,
    pub is_active: bool,
    pub cash_balance: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MonthlyFlowRawRow {
    pub month: String,
    pub inflow: i64,
    pub outflow: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DashboardMonthlyPoint {
    pub month: String,
    pub year: i32,
    pub month_number: u32,
    pub inflow: i64,
    pub outflow: i64,
    pub net: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DashboardDailyPaymentAllocationRow {
    pub fee_type_code: String,
    pub fund_code: String,
    pub category_code: String,
    pub amount: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DashboardDailyCashInflowRow {
    pub fund_code: String,
    pub category_code: String,
    pub amount: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct DashboardDailyReceiptSources {
    pub payment_allocations: Vec<DashboardDailyPaymentAllocationRow>,
    pub cash_inflows: Vec<DashboardDailyCashInflowRow>,
    pub admission_import_net: i64,
    pub savings_deposits: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DashboardDailyReceipts {
    pub date: Date,
    pub spp: i64,
    pub ppdb: i64,
    pub savings: i64,
    pub other: i64,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DashboardOpenPayerReceivableRow {
    pub payer_user_id: Uuid,
    pub payer_kind: PayerKind,
    pub remaining_amount: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DashboardBillItemRecapRow {
    pub payer_user_id: Uuid,
    pub payer_kind: PayerKind,
    pub fee_type_id: Uuid,
    pub fee_type_code: String,
    pub fee_type_name: String,
    pub fund_code: String,
    pub billed_amount: i64,
    pub paid_amount: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum PayerGroup {
    Class,
    Alumni,
    Applicant,
    Other,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DashboardClassActivityRecap {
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

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DashboardSummary {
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
    pub daily_receipts: DashboardDailyReceipts,
    pub activity_recaps_by_class: Vec<DashboardClassActivityRecap>,
    pub cash_accounts: Vec<DashboardCashAccountItem>,
    pub funds: Vec<DashboardFundItem>,
    pub monthly_series: Vec<DashboardMonthlyPoint>,
}
