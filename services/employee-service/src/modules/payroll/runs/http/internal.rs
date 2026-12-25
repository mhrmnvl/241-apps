use axum::extract::{RawQuery, State};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;

use super::dto::{PayrollRunDto, PayrollRunQuery, parse_run_query};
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
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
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
