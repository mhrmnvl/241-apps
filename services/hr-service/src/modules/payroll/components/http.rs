use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::routing::{get, patch};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use super::{
    CreateSalaryComponentInput, SalaryComponentDto, UpdateSalaryComponentInput, use_cases,
};
use crate::modules::payroll::error::{
    PayrollHttpError, PayrollUnprocessableEnvelope, parse_json_body,
};
use crate::state::HrState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListComponentsQuery {
    pub include_inactive: Option<bool>,
}

pub(super) fn router() -> Router<HrState> {
    Router::new()
        .route(
            "/payroll/components",
            get(handle_list_components).post(handle_create_component),
        )
        .route(
            "/payroll/components/{id}",
            patch(handle_update_component).delete(handle_delete_component),
        )
}

#[utoipa::path(
    get,
    path = "/payroll/components",
    tag = "Payroll Components",
    params(ListComponentsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<SalaryComponentDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_components(
    user: AuthenticatedUser,
    State(state): State<HrState>,
    Query(query): Query<ListComponentsQuery>,
) -> Result<ApiResponse<Vec<SalaryComponentDto>>, AppError> {
    assert_permissions(&user, &["payroll-components.read"])?;
    let items = use_cases::list(&state.pool, query.include_inactive.unwrap_or(false)).await?;
    Ok(ApiResponse::ok(items))
}

#[utoipa::path(
    post,
    path = "/payroll/components",
    tag = "Payroll Components",
    request_body = CreateSalaryComponentInput,
    responses(
        (status = 201, body = ApiResponse<SalaryComponentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 422, body = PayrollUnprocessableEnvelope)
    )
)]
pub(crate) async fn handle_create_component(
    user: AuthenticatedUser,
    State(state): State<HrState>,
    body: Bytes,
) -> Result<ApiResponse<SalaryComponentDto>, PayrollHttpError> {
    assert_permissions(&user, &["payroll-components.create"])?;
    let input: CreateSalaryComponentInput = parse_json_body(&body)?;
    Ok(ApiResponse::created(
        use_cases::create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/payroll/components/{id}",
    tag = "Payroll Components",
    params(("id" = Uuid, Path)),
    request_body = UpdateSalaryComponentInput,
    responses(
        (status = 200, body = ApiResponse<SalaryComponentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 422, body = PayrollUnprocessableEnvelope)
    )
)]
pub(crate) async fn handle_update_component(
    user: AuthenticatedUser,
    State(state): State<HrState>,
    Path(id): Path<Uuid>,
    body: Bytes,
) -> Result<ApiResponse<SalaryComponentDto>, PayrollHttpError> {
    assert_permissions(&user, &["payroll-components.update"])?;
    let input: UpdateSalaryComponentInput = parse_json_body(&body)?;
    Ok(ApiResponse::ok(
        use_cases::update(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/payroll/components/{id}",
    tag = "Payroll Components",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<SalaryComponentDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_component(
    user: AuthenticatedUser,
    State(state): State<HrState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<SalaryComponentDto>, AppError> {
    assert_permissions(&user, &["payroll-components.delete"])?;
    Ok(ApiResponse::ok(use_cases::delete(&state.pool, id).await?))
}
