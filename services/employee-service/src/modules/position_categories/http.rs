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

use super::domain::{
    CreatePositionCategoryInput, PositionCategoryDto, UpdatePositionCategoryInput,
};
use super::use_cases;
use crate::state::EmployeeState;

const DEFAULT_LIMIT: i64 = 10;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListPositionCategoriesQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub search: Option<String>,
}

pub(super) fn router() -> Router<EmployeeState> {
    Router::new()
        .route(
            "/position-categories",
            get(handle_list_position_categories).post(handle_create_position_category),
        )
        .route(
            "/position-categories/{id}",
            get(handle_get_position_category)
                .patch(handle_update_position_category)
                .delete(handle_delete_position_category),
        )
}

#[utoipa::path(
    get,
    path = "/position-categories",
    tag = "Position Categories",
    params(ListPositionCategoriesQuery),
    responses(
        (status = 200, body = PaginatedResponse<PositionCategoryDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_position_categories(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Query(query): Query<ListPositionCategoriesQuery>,
) -> Result<PaginatedResponse<PositionCategoryDto>, AppError> {
    assert_permissions(&user, &["positions.read"])?;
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
    path = "/position-categories/{id}",
    tag = "Position Categories",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<PositionCategoryDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_position_category(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<PositionCategoryDto>, AppError> {
    assert_permissions(&user, &["positions.read"])?;
    Ok(ApiResponse::ok(use_cases::get(&state.pool, id).await?))
}

#[utoipa::path(
    post,
    path = "/position-categories",
    tag = "Position Categories",
    request_body = CreatePositionCategoryInput,
    responses(
        (status = 201, body = ApiResponse<PositionCategoryDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_position_category(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Json(input): Json<CreatePositionCategoryInput>,
) -> Result<ApiResponse<PositionCategoryDto>, AppError> {
    assert_permissions(&user, &["positions.create"])?;
    Ok(ApiResponse::created(
        use_cases::create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/position-categories/{id}",
    tag = "Position Categories",
    params(("id" = Uuid, Path)),
    request_body = UpdatePositionCategoryInput,
    responses(
        (status = 200, body = ApiResponse<PositionCategoryDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_position_category(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdatePositionCategoryInput>,
) -> Result<ApiResponse<PositionCategoryDto>, AppError> {
    assert_permissions(&user, &["positions.update"])?;
    Ok(ApiResponse::ok(
        use_cases::update(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/position-categories/{id}",
    tag = "Position Categories",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Position category deleted"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_position_category(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["positions.delete"])?;
    use_cases::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
