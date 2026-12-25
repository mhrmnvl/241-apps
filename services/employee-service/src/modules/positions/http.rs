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

use super::domain::{CreatePositionInput, ListPositionsFilter, PositionDto, UpdatePositionInput};
use super::use_cases;
use crate::state::EmployeeState;

const DEFAULT_LIMIT: i64 = 10;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListPositionsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub is_active: Option<bool>,
}

pub(super) fn router() -> Router<EmployeeState> {
    Router::new()
        .route(
            "/positions",
            get(handle_list_positions).post(handle_create_position),
        )
        .route(
            "/positions/{id}",
            get(handle_get_position)
                .patch(handle_update_position)
                .delete(handle_delete_position),
        )
}

#[utoipa::path(
    get,
    path = "/positions",
    tag = "Positions",
    params(ListPositionsQuery),
    responses(
        (status = 200, body = PaginatedResponse<PositionDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_positions(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Query(query): Query<ListPositionsQuery>,
) -> Result<PaginatedResponse<PositionDto>, AppError> {
    assert_permissions(&user, &["positions.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: Some(query.limit.unwrap_or(DEFAULT_LIMIT)),
    }
    .validated()?;
    let filter = ListPositionsFilter {
        search: query.search,
        category_id: query.category_id,
        is_active: query.is_active,
    };
    let res = use_cases::list(&state.pool, &filter, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/positions/{id}",
    tag = "Positions",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<PositionDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_position(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<PositionDto>, AppError> {
    assert_permissions(&user, &["positions.read"])?;
    Ok(ApiResponse::ok(use_cases::get(&state.pool, id).await?))
}

#[utoipa::path(
    post,
    path = "/positions",
    tag = "Positions",
    request_body = CreatePositionInput,
    responses(
        (status = 201, body = ApiResponse<PositionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_position(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Json(input): Json<CreatePositionInput>,
) -> Result<ApiResponse<PositionDto>, AppError> {
    assert_permissions(&user, &["positions.create"])?;
    Ok(ApiResponse::created(
        use_cases::create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/positions/{id}",
    tag = "Positions",
    params(("id" = Uuid, Path)),
    request_body = UpdatePositionInput,
    responses(
        (status = 200, body = ApiResponse<PositionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_position(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdatePositionInput>,
) -> Result<ApiResponse<PositionDto>, AppError> {
    assert_permissions(&user, &["positions.update"])?;
    Ok(ApiResponse::ok(
        use_cases::update(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/positions/{id}",
    tag = "Positions",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Position deleted"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_position(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["positions.delete"])?;
    use_cases::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
