use axum::extract::{Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use super::dto::{
    AdmissionPaymentIntegrationItemDto, ListAdmissionPaymentsQuery, ListPayrollRunsQuery,
    PayrollRunIntegrationItemDto, PostAdmissionPaymentsRequest, PostAdmissionPaymentsResponseDto,
    PostPayrollRunRequest, PostPayrollRunResponseDto,
};
use super::use_cases;
use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route(
            "/finance-integrations/admission-payments",
            get(handle_list_admission_payments),
        )
        .route(
            "/finance-integrations/payroll-runs",
            get(handle_list_payroll_runs),
        )
}

pub(super) fn bulk_router() -> Router<FinanceState> {
    Router::new()
        .route(
            "/finance-integrations/admission-payments/post",
            post(handle_post_admission_payments),
        )
        .route(
            "/finance-integrations/payroll-runs/post",
            post(handle_post_payroll_run),
        )
}

#[utoipa::path(
    get,
    path = "/finance-integrations/admission-payments",
    tag = "Finance Integrations",
    params(ListAdmissionPaymentsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<AdmissionPaymentIntegrationItemDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_admission_payments(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListAdmissionPaymentsQuery>,
) -> Result<ApiResponse<Vec<AdmissionPaymentIntegrationItemDto>>, AppError> {
    assert_permissions(&user, &["finance-integrations.read"])?;
    let items = use_cases::list_admissions::execute(&state, query).await?;
    Ok(ApiResponse::ok(items))
}

#[utoipa::path(
    post,
    path = "/finance-integrations/admission-payments/post",
    tag = "Finance Integrations",
    request_body = PostAdmissionPaymentsRequest,
    responses(
        (status = 201, body = ApiResponse<PostAdmissionPaymentsResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_post_admission_payments(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<PostAdmissionPaymentsRequest>,
) -> Result<ApiResponse<PostAdmissionPaymentsResponseDto>, AppError> {
    assert_permissions(&user, &["finance-integrations.post"])?;
    let actor_id = user.user_uuid()?;
    let posted = use_cases::post_admissions::execute(&state, body, actor_id).await?;
    Ok(ApiResponse::created(posted))
}

#[utoipa::path(
    get,
    path = "/finance-integrations/payroll-runs",
    tag = "Finance Integrations",
    params(ListPayrollRunsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<PayrollRunIntegrationItemDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_payroll_runs(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListPayrollRunsQuery>,
) -> Result<ApiResponse<Vec<PayrollRunIntegrationItemDto>>, AppError> {
    assert_permissions(&user, &["finance-integrations.read"])?;
    let items = use_cases::list_payroll::execute(&state, query).await?;
    Ok(ApiResponse::ok(items))
}

#[utoipa::path(
    post,
    path = "/finance-integrations/payroll-runs/post",
    tag = "Finance Integrations",
    request_body = PostPayrollRunRequest,
    responses(
        (status = 201, body = ApiResponse<PostPayrollRunResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_post_payroll_run(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<PostPayrollRunRequest>,
) -> Result<ApiResponse<PostPayrollRunResponseDto>, AppError> {
    assert_permissions(&user, &["finance-integrations.post"])?;
    let actor_id = user.user_uuid()?;
    let posted = use_cases::post_payroll::execute(&state, body, actor_id).await?;
    Ok(ApiResponse::created(posted))
}
