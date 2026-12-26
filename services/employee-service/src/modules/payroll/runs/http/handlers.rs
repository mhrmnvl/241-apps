use axum::body::Bytes;
use axum::extract::{OriginalUri, Path, RawQuery, State};
use axum::http::Method;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;

use super::super::dto::{CreatePayrollRunInput, PayrollRunDto, PayrollRunQuery, parse_run_query};
use crate::modules::payroll::audit::assert_payroll_permission;
use crate::modules::payroll::error::{parse_json_body, parse_uuid_param};
use crate::modules::payroll::runs::use_cases;
use crate::state::EmployeeState;

#[utoipa::path(
    get,
    path = "/payroll/runs",
    tag = "Payroll Runs",
    params(PayrollRunQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<PayrollRunDto>>),
        (status = 503)
    )
)]
pub(crate) async fn handle_list_runs(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    uri: OriginalUri,
    method: Method,
    RawQuery(raw_query): RawQuery,
) -> Result<ApiResponse<Vec<PayrollRunDto>>, AppError> {
    assert_payroll_permission(
        state.audit_log.as_ref(),
        &user,
        &["payroll-runs.read"],
        None,
        &uri,
        &method,
    )
    .await?;
    let query = parse_run_query(raw_query.as_deref())?;
    Ok(ApiResponse::ok(use_cases::list::list(&state, query).await?))
}

#[utoipa::path(
    get,
    path = "/payroll/runs/{id}",
    tag = "Payroll Runs",
    params(("id" = uuid::Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<PayrollRunDto>),
        (status = 404),
        (status = 503)
    )
)]
pub(crate) async fn handle_get_run(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    uri: OriginalUri,
    method: Method,
    Path(raw_id): Path<String>,
) -> Result<ApiResponse<PayrollRunDto>, AppError> {
    assert_payroll_permission(
        state.audit_log.as_ref(),
        &user,
        &["payroll-runs.read"],
        Some(&raw_id),
        &uri,
        &method,
    )
    .await?;
    let id = parse_uuid_param(&raw_id)?;
    Ok(ApiResponse::ok(use_cases::list::detail(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/payroll/runs",
    tag = "Payroll Runs",
    request_body = CreatePayrollRunInput,
    responses(
        (status = 201, body = ApiResponse<PayrollRunDto>),
        (status = 409),
        (status = 503)
    )
)]
pub(crate) async fn handle_create_run(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    uri: OriginalUri,
    method: Method,
    body: Bytes,
) -> Result<ApiResponse<PayrollRunDto>, AppError> {
    assert_payroll_permission(
        state.audit_log.as_ref(),
        &user,
        &["payroll-runs.create"],
        None,
        &uri,
        &method,
    )
    .await?;
    let actor_id = user.user_uuid()?;
    let input: CreatePayrollRunInput = parse_json_body(&body)?;
    Ok(ApiResponse::created(
        use_cases::create::execute(&state, input, actor_id).await?,
    ))
}
