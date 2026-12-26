use axum::extract::{OriginalUri, Path, State};
use axum::http::Method;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;

use super::super::dto::{PayrollRunDto, RecalculatedPayrollRunDto};
use crate::modules::payroll::audit::{assert_payroll_permission, record_payroll_denied};
use crate::modules::payroll::error::parse_uuid_param;
use crate::modules::payroll::runs::use_cases;
use crate::state::EmployeeState;

#[utoipa::path(
    post,
    path = "/payroll/runs/{id}/recalculate",
    tag = "Payroll Runs",
    params(("id" = uuid::Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<RecalculatedPayrollRunDto>),
        (status = 404),
        (status = 409),
        (status = 422),
        (status = 503)
    )
)]
pub(crate) async fn handle_recalculate_run(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    uri: OriginalUri,
    method: Method,
    Path(raw_id): Path<String>,
) -> Result<ApiResponse<RecalculatedPayrollRunDto>, AppError> {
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
        (status = 404),
        (status = 409),
        (status = 503)
    )
)]
pub(crate) async fn handle_submit_run(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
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
        (status = 404),
        (status = 409),
        (status = 503)
    )
)]
pub(crate) async fn handle_approve_run(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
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
    let approved = use_cases::approve::execute(&state, id, actor_id).await;
    if let Err(AppError::Forbidden { .. }) = approved {
        record_payroll_denied(
            state.audit_log.as_ref(),
            Some(&user.user_id),
            Some(&raw_id),
            &uri,
            &method,
        )
        .await;
    }
    Ok(ApiResponse::ok(approved?))
}
