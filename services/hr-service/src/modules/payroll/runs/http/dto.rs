use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::payroll::domain::{PayrollRunKind, PayrollRunStatus, PreviousDraftComparison};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PayrollActorDto {
    pub id: Uuid,
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PayrollRunTotalsDto {
    pub employee_count: i64,
    pub gross: i64,
    pub deductions: i64,
    pub net: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PayrollRunDto {
    pub id: Uuid,
    pub year: i32,
    pub month: i32,
    pub kind: PayrollRunKind,
    pub sequence: i32,
    pub status: PayrollRunStatus,
    pub rounding_rule: String,
    pub note: Option<String>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub approved_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub totals: PayrollRunTotalsDto,
    pub created_by: PayrollActorDto,
    pub submitted_by: Option<PayrollActorDto>,
    pub approved_by: Option<PayrollActorDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RecalculatedPayrollRunDto {
    pub id: Uuid,
    pub year: i32,
    pub month: i32,
    pub kind: PayrollRunKind,
    pub sequence: i32,
    pub status: PayrollRunStatus,
    pub rounding_rule: String,
    pub note: Option<String>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub approved_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub totals: PayrollRunTotalsDto,
    pub created_by: PayrollActorDto,
    pub submitted_by: Option<PayrollActorDto>,
    pub approved_by: Option<PayrollActorDto>,
    pub previous_draft: PreviousDraftComparison,
}

impl RecalculatedPayrollRunDto {
    pub(crate) fn from_run(run: PayrollRunDto, previous_draft: PreviousDraftComparison) -> Self {
        Self {
            id: run.id,
            year: run.year,
            month: run.month,
            kind: run.kind,
            sequence: run.sequence,
            status: run.status,
            rounding_rule: run.rounding_rule,
            note: run.note,
            submitted_at: run.submitted_at,
            approved_at: run.approved_at,
            created_at: run.created_at,
            totals: run.totals,
            created_by: run.created_by,
            submitted_by: run.submitted_by,
            approved_by: run.approved_by,
            previous_draft,
        }
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreatePayrollRunInput {
    pub year: i32,
    pub month: i32,
    #[serde(default)]
    pub kind: Option<PayrollRunKind>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct PayrollRunQuery {
    pub year: Option<i32>,
    pub status: Option<PayrollRunStatus>,
}

fn parse_year_param(raw: &str) -> Result<Option<i32>, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let year: i32 = trimmed
        .parse()
        .map_err(|_| AppError::bad_request_code("INVALID_YEAR", "Parameter year tidak valid"))?;
    if !(2000..=2100).contains(&year) {
        return Err(AppError::bad_request_code(
            "INVALID_YEAR",
            "Parameter year harus antara 2000 dan 2100",
        ));
    }
    Ok(Some(year))
}

fn parse_status_param(raw: &str) -> Result<Option<PayrollRunStatus>, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    match trimmed {
        "DRAFT" => Ok(Some(PayrollRunStatus::Draft)),
        "SUBMITTED" => Ok(Some(PayrollRunStatus::Submitted)),
        "APPROVED" => Ok(Some(PayrollRunStatus::Approved)),
        _ => Err(AppError::bad_request_code(
            "INVALID_STATUS",
            "Parameter status tidak valid",
        )),
    }
}

pub(crate) fn parse_run_query(raw: Option<&str>) -> Result<PayrollRunQuery, AppError> {
    let mut query = PayrollRunQuery::default();
    let Some(raw) = raw.filter(|s| !s.is_empty()) else {
        return Ok(query);
    };
    let mut seen_year = false;
    let mut seen_status = false;
    for pair in raw.split('&').filter(|s| !s.is_empty()) {
        let (key, val) = pair.split_once('=').unwrap_or((pair, ""));
        match key {
            "year" if !seen_year => {
                seen_year = true;
                query.year = parse_year_param(val)?;
            }
            "status" if !seen_status => {
                seen_status = true;
                query.status = parse_status_param(val)?;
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
