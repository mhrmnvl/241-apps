use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::enums::{AttendanceDriver, SalaryComponentType};
use crate::platform::presence_lookup::MonthlyPresenceSummary;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectiveAssignment {
    pub user_id: Uuid,
    pub component_id: Uuid,
    pub component_code: String,
    pub component_name: String,
    pub component_type: SalaryComponentType,
    pub driver: Option<AttendanceDriver>,
    pub amount: Option<i64>,
    pub rate: Option<i64>,
    pub effective_from: NaiveDate,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PayslipAttendance {
    pub present_days: i32,
    pub absent_days: i32,
    pub late_count: i32,
    pub late_minutes: i32,
    pub early_leave_count: i32,
    pub leave_days: i32,
    pub official_duty_days: i32,
}

impl From<&MonthlyPresenceSummary> for PayslipAttendance {
    fn from(summary: &MonthlyPresenceSummary) -> Self {
        Self {
            present_days: summary.present_days,
            absent_days: summary.absent_days,
            late_count: summary.late_count,
            late_minutes: summary.late_minutes,
            early_leave_count: summary.early_leave_count,
            leave_days: summary.leave_days,
            official_duty_days: summary.official_duty_days,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ComposedPayslipLine {
    pub component_id: Option<Uuid>,
    pub component_code: String,
    pub component_name: String,
    pub component_type: SalaryComponentType,
    pub amount: i64,
    pub driver: Option<AttendanceDriver>,
    pub driver_count: Option<i32>,
    pub rate: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposedPayslip {
    pub user_id: Uuid,
    pub gross: i64,
    pub deductions: i64,
    pub net: i64,
    pub attendance: PayslipAttendance,
    pub lines: Vec<ComposedPayslipLine>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayslipNetSnapshot {
    pub user_id: Uuid,
    pub display_name: Option<String>,
    pub net: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PayslipNetChange {
    pub user_id: Uuid,
    pub display_name: Option<String>,
    pub previous_net: i64,
    pub current_net: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PreviousDraftComparison {
    pub net: i64,
    pub changed_payslips: Vec<PayslipNetChange>,
}
