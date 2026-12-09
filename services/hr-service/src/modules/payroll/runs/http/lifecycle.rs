use axum::extract::{OriginalUri, Path, State};
use axum::http::Method;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use super::dto::{PayrollRunDto, RecalculatedPayrollRunDto};
use crate::modules::payroll::audit::assert_payroll_permission;
use crate::modules::payroll::error::{
    PayrollHttpError, PayrollUnprocessableEnvelope, parse_uuid_param,
};
use crate::modules::payroll::runs::use_cases;
use crate::state::HrState;

#[utoipa::path(
    post,
    path = "/payroll/runs/{id}/recalculate",
    tag = "Payroll Runs",
    params(("id" = uuid::Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<RecalculatedPayrollRunDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 422, body = PayrollUnprocessableEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_recalculate_run(
    user: AuthenticatedUser,
    State(state): State<HrState>,
    uri: OriginalUri,
    method: Method,
    Path(raw_id): Path<String>,
) -> Result<ApiResponse<RecalculatedPayrollRunDto>, PayrollHttpError> {
    assert_payroll_permission(
        state.audit_log.as_ref(),
        &user,
        &["payroll-runs.update"],
        Some(&raw_id),
        &uri,
        &method,
    )
    .await?;
    let actor_id = user.user_uuid()?;
    let id = parse_uuid_param(&raw_id)?;
    Ok(ApiResponse::ok(
        use_cases::recalculate::execute(&state, id, actor_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/payroll/runs/{id}/submit",
    tag = "Payroll Runs",
    params(("id" = uuid::Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<PayrollRunDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_submit_run(
    user: AuthenticatedUser,
    State(state): State<HrState>,
    uri: OriginalUri,
    method: Method,
    Path(raw_id): Path<String>,
) -> Result<ApiResponse<PayrollRunDto>, AppError> {
    assert_payroll_permission(
        state.audit_log.as_ref(),
        &user,
        &["payroll-runs.update"],
        Some(&raw_id),
        &uri,
        &method,
    )
    .await?;
    let actor_id = user.user_uuid()?;
    let id = parse_uuid_param(&raw_id)?;
    Ok(ApiResponse::ok(
        use_cases::submit::execute(&state, id, actor_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/payroll/runs/{id}/approve",
    tag = "Payroll Runs",
    params(("id" = uuid::Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<PayrollRunDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_approve_run(
    user: AuthenticatedUser,
    State(state): State<HrState>,
    uri: OriginalUri,
    method: Method,
    Path(raw_id): Path<String>,
) -> Result<ApiResponse<PayrollRunDto>, AppError> {
    assert_payroll_permission(
        state.audit_log.as_ref(),
        &user,
        &["payroll-runs.approve"],
        Some(&raw_id),
        &uri,
        &method,
    )
    .await?;
    let actor_id = user.user_uuid()?;
    let id = parse_uuid_param(&raw_id)?;
    Ok(ApiResponse::ok(
        use_cases::approve::execute(&state, id, actor_id, &uri, &method).await?,
    ))
}
