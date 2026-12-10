pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::domain::{
    AttendanceDriver, PayrollRunKind, PayrollRunStatus, PayslipAttendance, SalaryComponentType,
};
use crate::state::HrState;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PayslipLineDto {
    pub component_code: String,
    pub component_name: String,
    pub component_type: SalaryComponentType,
    pub amount: i64,
    pub driver: Option<AttendanceDriver>,
    pub driver_count: Option<i32>,
    pub rate: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PayslipRunRefDto {
    pub id: Uuid,
    pub year: i32,
    pub month: i32,
    pub kind: PayrollRunKind,
    pub status: PayrollRunStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PayslipEmployeeDto {
    pub user_id: Uuid,
    pub display_name: Option<String>,
    pub identifier: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PayslipDetailDto {
    pub id: Uuid,
    pub run: PayslipRunRefDto,
    pub employee: PayslipEmployeeDto,
    pub attendance: PayslipAttendance,
    pub lines: Vec<PayslipLineDto>,
    pub gross: i64,
    pub deductions: i64,
    pub net: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PayslipSummaryDto {
    pub id: Uuid,
    pub employee: PayslipEmployeeDto,
    pub gross: i64,
    pub deductions: i64,
    pub net: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LatestPayslipPeriodDto {
    pub year: i32,
    pub month: i32,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct MyPayslipQuery {
    pub year: Option<i32>,
    pub month: Option<i32>,
}

fn parse_bounded_int(
    raw: &str,
    min: i32,
    max: i32,
    code: &str,
    field: &str,
) -> Result<Option<i32>, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let val: i32 = trimmed
        .parse()
        .map_err(|_| AppError::bad_request_code(code, format!("Parameter {field} tidak valid")))?;
    if !(min..=max).contains(&val) {
        return Err(AppError::bad_request_code(
            code,
            format!("Parameter {field} harus antara {min} dan {max}"),
        ));
    }
    Ok(Some(val))
}

pub(super) fn parse_my_payslip_query(raw: Option<&str>) -> Result<MyPayslipQuery, AppError> {
    let mut query = MyPayslipQuery::default();
    let Some(raw) = raw.filter(|s| !s.is_empty()) else {
        return Ok(query);
    };
    let mut seen_year = false;
    let mut seen_month = false;
    for pair in raw.split('&').filter(|s| !s.is_empty()) {
        let (key, val) = pair.split_once('=').unwrap_or((pair, ""));
        match key {
            "year" if !seen_year => {
                seen_year = true;
                query.year = parse_bounded_int(val, 2000, 2100, "INVALID_YEAR", "year")?;
            }
            "month" if !seen_month => {
                seen_month = true;
                query.month = parse_bounded_int(val, 1, 12, "INVALID_MONTH", "month")?;
            }
            _ => {
                return Err(AppError::bad_request_code(
                    "INVALID_QUERY",
                    format!("Parameter query tidak valid: {key}"),
                ));
            }
        }
    }
    Ok(query)
}

pub(super) fn router() -> Router<HrState> {
    http::router()
}
