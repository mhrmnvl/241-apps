use axum::extract::rejection::JsonRejection;
use axum::extract::{RawQuery, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::{ApiResponse, PaginatedResponse};
use utoipa::OpenApi;

use super::domain::{
    InternalApplicationsQuery, InternalByUsersRequest, InternalPaymentsQuery,
    validate_by_users_request,
};
use super::query::{parse_internal_applications_query, parse_internal_payments_query};
use crate::modules::applications::{
    InternalApplicationDto, find_internal_applications, find_internal_applications_by_users,
};
use crate::modules::bank_accounts::BankAccountRefDto;
use crate::modules::payments::{InternalPaymentDto, find_internal_payments};
use crate::state::AdmissionState;

#[derive(OpenApi)]
#[openapi(
    paths(handle_list_applications, handle_by_users, handle_list_payments),
    components(schemas(
        InternalByUsersRequest,
        InternalApplicationDto,
        InternalPaymentDto,
        BankAccountRefDto
    ))
)]
pub(crate) struct InternalApi;

pub(super) fn router() -> Router<AdmissionState> {
    Router::new()
        .route(
            "/admissions/internal/applications",
            get(handle_list_applications),
        )
        .route(
            "/admissions/internal/applications/by-users",
            post(handle_by_users),
        )
        .route("/admissions/internal/payments", get(handle_list_payments))
}

#[utoipa::path(
    get,
    path = "/admissions/internal/applications",
    operation_id = "handle_internal_list_applications",
    tag = "Admission — Internal",
    params(InternalApplicationsQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = PaginatedResponse<InternalApplicationDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_applications(
    _token: ProvisioningToken,
    State(state): State<AdmissionState>,
    RawQuery(raw_query): RawQuery,
) -> Result<PaginatedResponse<InternalApplicationDto>, AppError> {
    let filter = parse_internal_applications_query(raw_query.as_deref())?;
    let page = filter.page.validated()?;
    let (rows, total) = find_internal_applications(
        &state.pool,
        filter.search.as_deref(),
        filter.status,
        filter.wave_id,
        page,
    )
    .await?;
    Ok(PaginatedResponse::new(rows, total, page.page, page.limit))
}

#[utoipa::path(
    post,
    path = "/admissions/internal/applications/by-users",
    operation_id = "handle_internal_by_users",
    tag = "Admission — Internal",
    request_body = InternalByUsersRequest,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<InternalApplicationDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_by_users(
    _token: ProvisioningToken,
    State(state): State<AdmissionState>,
    body: Result<Json<InternalByUsersRequest>, JsonRejection>,
) -> Result<ApiResponse<Vec<InternalApplicationDto>>, AppError> {
    let Json(req) = body.map_err(|_| AppError::bad_request("INVALID_BODY"))?;
    validate_by_users_request(&req)?;
    let rows = find_internal_applications_by_users(&state.pool, &req.user_ids).await?;
    Ok(ApiResponse::ok(rows))
}

#[utoipa::path(
    get,
    path = "/admissions/internal/payments",
    operation_id = "handle_internal_list_payments",
    tag = "Admission — Internal",
    params(InternalPaymentsQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<InternalPaymentDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_payments(
    _token: ProvisioningToken,
    State(state): State<AdmissionState>,
    RawQuery(raw_query): RawQuery,
) -> Result<ApiResponse<Vec<InternalPaymentDto>>, AppError> {
    let filter = parse_internal_payments_query(raw_query.as_deref())?;
    let rows = find_internal_payments(&state.pool, &filter.statuses, filter.limit).await?;
    Ok(ApiResponse::ok(rows))
}
