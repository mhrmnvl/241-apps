use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::super::domain::{
    AdminPageListQuery, CreatePageInput, PageVersionInput, PortalPageDto, UpdatePageInput,
};
use super::super::use_cases::pages;
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/pages",
    tag = "Portal Pages",
    params(AdminPageListQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<PortalPageDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_pages(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Query(query): Query<AdminPageListQuery>,
) -> Result<ApiResponse<Vec<PortalPageDto>>, AppError> {
    assert_permissions(&user, &["portal-pages.read"])?;
    Ok(ApiResponse::ok(pages::list_pages(&state, query).await?))
}

#[utoipa::path(
    get,
    path = "/portal/pages/{id}",
    tag = "Portal Pages",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<PortalPageDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_page(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<PortalPageDto>, AppError> {
    assert_permissions(&user, &["portal-pages.read"])?;
    Ok(ApiResponse::ok(pages::get_page(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/portal/pages",
    tag = "Portal Pages",
    request_body = CreatePageInput,
    responses(
        (status = 201, body = ApiResponse<PortalPageDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_page(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Json(input): Json<CreatePageInput>,
) -> Result<ApiResponse<PortalPageDto>, AppError> {
    assert_permissions(&user, &["portal-pages.create"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        pages::create_page(&state, actor_id, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/portal/pages/{id}",
    tag = "Portal Pages",
    params(("id" = Uuid, Path)),
    request_body = UpdatePageInput,
    responses(
        (status = 200, body = ApiResponse<PortalPageDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_page(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdatePageInput>,
) -> Result<ApiResponse<PortalPageDto>, AppError> {
    assert_permissions(&user, &["portal-pages.update"])?;
    Ok(ApiResponse::ok(
        pages::update_page(&state, id, input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/pages/{id}/publish",
    tag = "Portal Pages",
    params(("id" = Uuid, Path)),
    request_body = PageVersionInput,
    responses(
        (status = 200, body = ApiResponse<PortalPageDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_publish_page(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<PageVersionInput>,
) -> Result<ApiResponse<PortalPageDto>, AppError> {
    assert_permissions(&user, &["portal-pages.publish"])?;
    Ok(ApiResponse::ok(
        pages::publish_page(&state, id, input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/pages/{id}/unpublish",
    tag = "Portal Pages",
    params(("id" = Uuid, Path)),
    request_body = PageVersionInput,
    responses(
        (status = 200, body = ApiResponse<PortalPageDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_unpublish_page(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<PageVersionInput>,
) -> Result<ApiResponse<PortalPageDto>, AppError> {
    assert_permissions(&user, &["portal-pages.publish"])?;
    Ok(ApiResponse::ok(
        pages::unpublish_page(&state, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/portal/pages/{id}",
    tag = "Portal Pages",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Halaman berhasil dihapus"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_page(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["portal-pages.delete"])?;
    pages::delete_page(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
