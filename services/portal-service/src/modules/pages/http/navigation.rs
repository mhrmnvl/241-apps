use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::super::domain::{
    CreateNavItemInput, NavItemDto, ReorderNavItemsInput, UpdateNavItemInput,
};
use super::super::use_cases::navigation;
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/navigation",
    tag = "Portal Navigation",
    responses(
        (status = 200, body = ApiResponse<Vec<NavItemDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_nav_items(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
) -> Result<ApiResponse<Vec<NavItemDto>>, AppError> {
    assert_permissions(&user, &["portal-pages.read"])?;
    Ok(ApiResponse::ok(navigation::list_nav_items(&state).await?))
}

#[utoipa::path(
    post,
    path = "/portal/navigation",
    tag = "Portal Navigation",
    request_body = CreateNavItemInput,
    responses(
        (status = 201, body = ApiResponse<NavItemDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_nav_item(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Json(input): Json<CreateNavItemInput>,
) -> Result<ApiResponse<NavItemDto>, AppError> {
    assert_permissions(&user, &["portal-pages.update"])?;
    Ok(ApiResponse::created(
        navigation::create_nav_item(&state, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/portal/navigation/order",
    tag = "Portal Navigation",
    request_body = ReorderNavItemsInput,
    responses(
        (status = 204, description = "Urutan navigasi diperbarui"),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_reorder_nav_items(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Json(input): Json<ReorderNavItemsInput>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["portal-pages.update"])?;
    navigation::reorder_nav_items(&state, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    patch,
    path = "/portal/navigation/{id}",
    tag = "Portal Navigation",
    params(("id" = Uuid, Path)),
    request_body = UpdateNavItemInput,
    responses(
        (status = 200, body = ApiResponse<NavItemDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_nav_item(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateNavItemInput>,
) -> Result<ApiResponse<NavItemDto>, AppError> {
    assert_permissions(&user, &["portal-pages.update"])?;
    Ok(ApiResponse::ok(
        navigation::update_nav_item(&state, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/portal/navigation/{id}",
    tag = "Portal Navigation",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Item navigasi dihapus"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_nav_item(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["portal-pages.update"])?;
    navigation::delete_nav_item(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
