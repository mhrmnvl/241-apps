use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::change_log::add_change_detail;
use platform_core::error::AppError;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::roles::domain::{
    AssignRoleDto, CreateRoleDto, RoleWithPermissionsResponseDto, UpdateRoleDto,
};
use crate::modules::roles::use_cases;
use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    Router::new()
        .route("/roles", get(list_roles).post(create_role))
        .route(
            "/roles/{id}",
            get(get_role).patch(update_role).delete(delete_role),
        )
        .route("/roles/{id}/assign", post(assign_role))
        .route("/roles/{id}/users/{userId}", delete(unassign_role))
}

#[utoipa::path(
    get,
    path = "/roles",
    operation_id = "list_roles",
    tag = "Roles",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<Vec<RoleWithPermissionsResponseDto>>), (status = 401), (status = 403))
)]
pub async fn list_roles(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
) -> Result<ApiResponse<Vec<RoleWithPermissionsResponseDto>>, AppError> {
    assert_permissions(&user, &["roles.read"])?;
    let caller_id = parse_caller_id(&user)?;
    Ok(ApiResponse::ok(
        use_cases::list_roles::execute(&state.pool, caller_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/roles/{id}",
    operation_id = "get_role",
    tag = "Roles",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Role UUID")),
    responses((status = 200, body = ApiResponse<RoleWithPermissionsResponseDto>), (status = 401), (status = 403), (status = 404))
)]
pub async fn get_role(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<RoleWithPermissionsResponseDto>, AppError> {
    assert_permissions(&user, &["roles.read"])?;
    let caller_id = parse_caller_id(&user)?;
    Ok(ApiResponse::ok(
        use_cases::get_role::execute(&state.pool, id, caller_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/roles",
    operation_id = "create_role",
    tag = "Roles",
    security(("bearer_auth" = [])),
    request_body = CreateRoleDto,
    responses((status = 201, body = ApiResponse<RoleWithPermissionsResponseDto>), (status = 401), (status = 403), (status = 409))
)]
pub async fn create_role(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Json(dto): Json<CreateRoleDto>,
) -> Result<ApiResponse<RoleWithPermissionsResponseDto>, AppError> {
    assert_permissions(&user, &["roles.create"])?;
    Ok(ApiResponse::created(
        use_cases::create_role::execute(&state.pool, &dto).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/roles/{id}",
    operation_id = "update_role",
    tag = "Roles",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Role UUID")),
    request_body = UpdateRoleDto,
    responses((status = 200, body = ApiResponse<RoleWithPermissionsResponseDto>), (status = 401), (status = 403), (status = 404))
)]
pub async fn update_role(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
    Json(dto): Json<UpdateRoleDto>,
) -> Result<ApiResponse<RoleWithPermissionsResponseDto>, AppError> {
    assert_permissions(&user, &["roles.update"])?;
    Ok(ApiResponse::ok(
        use_cases::update_role::execute(&state.pool, id, &dto).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/roles/{id}",
    operation_id = "delete_role",
    tag = "Roles",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Role UUID")),
    responses((status = 204), (status = 401), (status = 403), (status = 404))
)]
pub async fn delete_role(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["roles.delete"])?;
    use_cases::delete_role::execute(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/roles/{id}/assign",
    operation_id = "assign_role_to_user",
    tag = "Roles",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Role UUID")),
    request_body = AssignRoleDto,
    responses((status = 200), (status = 401), (status = 403), (status = 404), (status = 409))
)]
pub async fn assign_role(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
    Json(dto): Json<AssignRoleDto>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["roles.assign"])?;
    let caller_id = parse_caller_id(&user)?;
    add_change_detail("userId", dto.user_id.to_string());
    use_cases::assign_role::execute(&state.pool, id, dto.user_id, caller_id).await?;
    Ok(StatusCode::OK)
}

#[utoipa::path(
    delete,
    path = "/roles/{id}/users/{userId}",
    operation_id = "unassign_role",
    tag = "Roles",
    security(("bearer_auth" = [])),
    params(
        ("id" = Uuid, Path, description = "Role UUID"),
        ("userId" = Uuid, Path, description = "User UUID")
    ),
    responses((status = 204), (status = 401), (status = 403), (status = 404))
)]
pub async fn unassign_role(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path((id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["roles.assign"])?;
    let caller_id = parse_caller_id(&user)?;
    use_cases::unassign_role::execute(&state.pool, id, user_id, caller_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn parse_caller_id(user: &AuthenticatedUser) -> Result<Uuid, AppError> {
    Uuid::parse_str(&user.user_id).map_err(|_| AppError::unauthorized("INVALID_USER_ID"))
}
