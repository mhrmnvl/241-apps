use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use super::domain::{CreateEmploymentTypeInput, EmploymentTypeDto, UpdateEmploymentTypeInput};
use super::use_cases;
use crate::state::EmployeeState;

const DEFAULT_LIMIT: i64 = 10;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListEmploymentTypesQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub search: Option<String>,
}

pub(super) fn router() -> Router<EmployeeState> {
    Router::new()
        .route(
            "/employment-types",
            get(handle_list_employment_types).post(handle_create_employment_type),
        )
        .route(
            "/employment-types/{id}",
            get(handle_get_employment_type)
                .patch(handle_update_employment_type)
                .delete(handle_delete_employment_type),
        )
}

#[utoipa::path(
    get,
    path = "/employment-types",
    tag = "Employment Types",
    params(ListEmploymentTypesQuery),
    responses(
        (status = 200, body = PaginatedResponse<EmploymentTypeDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_employment_types(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Query(query): Query<ListEmploymentTypesQuery>,
) -> Result<PaginatedResponse<EmploymentTypeDto>, AppError> {
    assert_permissions(&user, &["employment-types.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: Some(query.limit.unwrap_or(DEFAULT_LIMIT)),
    }
    .validated()?;
    let res = use_cases::list(&state.pool, query.search.as_deref(), page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/employment-types/{id}",
    tag = "Employment Types",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<EmploymentTypeDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_employment_type(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<EmploymentTypeDto>, AppError> {
    assert_permissions(&user, &["employment-types.read"])?;
    Ok(ApiResponse::ok(use_cases::get(&state.pool, id).await?))
}

#[utoipa::path(
    post,
    path = "/employment-types",
    tag = "Employment Types",
    request_body = CreateEmploymentTypeInput,
    responses(
        (status = 201, body = ApiResponse<EmploymentTypeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_employment_type(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Json(input): Json<CreateEmploymentTypeInput>,
) -> Result<ApiResponse<EmploymentTypeDto>, AppError> {
    assert_permissions(&user, &["employment-types.create"])?;
    Ok(ApiResponse::created(
        use_cases::create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/employment-types/{id}",
    tag = "Employment Types",
    params(("id" = Uuid, Path)),
    request_body = UpdateEmploymentTypeInput,
    responses(
        (status = 200, body = ApiResponse<EmploymentTypeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_employment_type(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateEmploymentTypeInput>,
) -> Result<ApiResponse<EmploymentTypeDto>, AppError> {
    assert_permissions(&user, &["employment-types.update"])?;
    Ok(ApiResponse::ok(
        use_cases::update(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/employment-types/{id}",
    tag = "Employment Types",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Employment type deleted"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_employment_type(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["employment-types.delete"])?;
    use_cases::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
