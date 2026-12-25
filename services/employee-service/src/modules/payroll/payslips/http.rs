use axum::Router;
use axum::extract::{OriginalUri, Path, RawQuery, State};
use axum::http::Method;
use axum::routing::get;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use super::{
    LatestPayslipPeriodDto, MyPayslipQuery, PayslipDetailDto, PayslipSummaryDto,
    parse_my_payslip_query, use_cases,
};
use crate::modules::payroll::audit::assert_payroll_permission;
use crate::modules::payroll::error::parse_uuid_param;
use crate::state::EmployeeState;

pub(super) fn router() -> Router<EmployeeState> {
    Router::new()
        .route("/payroll/payslips/me", get(handle_my_payslip))
        .route(
            "/payroll/payslips/me/latest-period",
            get(handle_my_latest_period),
        )
        .route("/payroll/payslips/{id}", get(handle_get_payslip))
        .route("/payroll/runs/{id}/payslips", get(handle_list_run_payslips))
}

async fn check_perm(
    state: &EmployeeState,
    user: &AuthenticatedUser,
    perm: &str,
    resource_id: Option<&str>,
    uri: &OriginalUri,
    method: &Method,
) -> Result<(), AppError> {
    assert_payroll_permission(
        state.audit_log.as_ref(),
        user,
        &[perm],
        resource_id,
        uri,
        method,
    )
    .await
}

#[utoipa::path(
    get,
    path = "/payroll/payslips/me",
    tag = "Payroll Payslips",
    params(MyPayslipQuery),
    responses(
        (status = 200, body = ApiResponse<PayslipDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_my_payslip(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    uri: OriginalUri,
    method: Method,
    RawQuery(raw_query): RawQuery,
) -> Result<ApiResponse<PayslipDetailDto>, AppError> {
    check_perm(
        &state,
        &user,
        "payroll-payslips.read-own",
        None,
        &uri,
        &method,
    )
    .await?;
    let user_id = user.user_uuid()?;
    let query = parse_my_payslip_query(raw_query.as_deref())?;
    Ok(ApiResponse::ok(
        use_cases::get_mine(&state, user_id, query).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/payroll/payslips/me/latest-period",
    tag = "Payroll Payslips",
    responses(
        (status = 200, body = ApiResponse<Option<LatestPayslipPeriodDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_my_latest_period(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    uri: OriginalUri,
    method: Method,
) -> Result<ApiResponse<Option<LatestPayslipPeriodDto>>, AppError> {
    check_perm(
        &state,
        &user,
        "payroll-payslips.read-own",
        None,
        &uri,
        &method,
    )
    .await?;
    let user_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::get_latest_period(&state, user_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/payroll/payslips/{id}",
    tag = "Payroll Payslips",
    params(("id" = uuid::Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<PayslipDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_payslip(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    uri: OriginalUri,
    method: Method,
    Path(raw_id): Path<String>,
) -> Result<ApiResponse<PayslipDetailDto>, AppError> {
    check_perm(
        &state,
        &user,
        "payroll-payslips.read",
        Some(&raw_id),
        &uri,
        &method,
    )
    .await?;
    let actor_id = user.user_uuid()?;
    let id = parse_uuid_param(&raw_id)?;
    Ok(ApiResponse::ok(
        use_cases::get_by_id(&state, id, actor_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/payroll/runs/{id}/payslips",
    tag = "Payroll Payslips",
    params(("id" = uuid::Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<Vec<PayslipSummaryDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_run_payslips(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    uri: OriginalUri,
    method: Method,
    Path(raw_id): Path<String>,
) -> Result<ApiResponse<Vec<PayslipSummaryDto>>, AppError> {
    check_perm(
        &state,
        &user,
        "payroll-payslips.read",
        Some(&raw_id),
        &uri,
        &method,
    )
    .await?;
    let actor_id = user.user_uuid()?;
    let run_id = parse_uuid_param(&raw_id)?;
    Ok(ApiResponse::ok(
        use_cases::list_for_run(&state, run_id, actor_id).await?,
    ))
}
