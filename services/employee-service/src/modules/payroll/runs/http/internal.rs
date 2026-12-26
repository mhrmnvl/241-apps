use axum::extract::{RawQuery, State};
use service_kit::error::AppError;
use service_kit::provisioning::ProvisioningToken;
use service_kit::response::ApiResponse;

use super::super::dto::{PayrollRunDto, PayrollRunQuery, parse_run_query};
use crate::modules::payroll::runs::use_cases;
use crate::state::EmployeeState;

#[utoipa::path(
    get,
    path = "/payroll/internal/runs",
    tag = "Payroll Internal",
    params(PayrollRunQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<PayrollRunDto>>),
        (status = 503)
    )
)]
pub(crate) async fn handle_internal_list_runs(
    _token: ProvisioningToken,
    State(state): State<EmployeeState>,
    RawQuery(raw_query): RawQuery,
) -> Result<ApiResponse<Vec<PayrollRunDto>>, AppError> {
    let query = parse_run_query(raw_query.as_deref())?;
    Ok(ApiResponse::ok(use_cases::list::list(&state, query).await?))
}
