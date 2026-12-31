use axum::Json;
use axum::extract::{Path, Query, State};
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::super::domain::{CreateWorkRequest, UpdateWorkRequest, WorkAdminDto, WorkListQuery};
use super::super::use_cases;
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/works",
    tag = "Portal Works",
    params(WorkListQuery),
    responses(
        (status = 200, body = PaginatedResponse<WorkAdminDto>),
    )
)]
pub(crate) async fn handle_list_works(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Query(query): Query<WorkListQuery>,
) -> Result<PaginatedResponse<WorkAdminDto>, AppError> {
    assert_permissions(&user, &["portal-works.read"])?;
    use_cases::list_works(&state, query).await
}

#[utoipa::path(
    get,
    path = "/portal/works/{id}",
    tag = "Portal Works",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<WorkAdminDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_get_work(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<WorkAdminDto>, AppError> {
    assert_permissions(&user, &["portal-works.read"])?;
    Ok(ApiResponse::ok(use_cases::get_work(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/portal/works",
    tag = "Portal Works",
    request_body = CreateWorkRequest,
    responses(
        (status = 201, body = ApiResponse<WorkAdminDto>),
    )
)]
pub(crate) async fn handle_create_work(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Json(input): Json<CreateWorkRequest>,
) -> Result<ApiResponse<WorkAdminDto>, AppError> {
    assert_permissions(&user, &["portal-works.create"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::create_work(&state, actor_id, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/portal/works/{id}",
    tag = "Portal Works",
    params(("id" = Uuid, Path)),
    request_body = UpdateWorkRequest,
    responses(
        (status = 200, body = ApiResponse<WorkAdminDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_update_work(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateWorkRequest>,
) -> Result<ApiResponse<WorkAdminDto>, AppError> {
    assert_permissions(&user, &["portal-works.update"])?;
    Ok(ApiResponse::ok(
        use_cases::update_work(&state, id, input).await?,
    ))
}
