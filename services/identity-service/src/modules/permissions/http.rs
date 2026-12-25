use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, patch, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::change_log::add_change_detail;
use platform_core::error::AppError;
use platform_core::patch::PatchBody;
use platform_core::response::ApiResponse;
use serde_json::json;
use uuid::Uuid;

use crate::modules::audit_logs::use_cases::ingest::{LocalAuditLog, audit_change};
use crate::modules::permissions::domain::{
    AssignPermissionDto, CreatePermissionDto, PermissionCatalogItemResponseDto,
    PermissionItemResponseDto, PermissionSyncResponseDto, UpdatePermissionDto,
};
use crate::modules::permissions::use_cases;
use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    Router::new()
        .route(
            "/permissions",
            get(handle_list_permissions).post(handle_create_permission),
        )
        .route("/permissions/sync", post(handle_sync_permissions))
        .route(
            "/permissions/{id}",
            patch(handle_update_permission).delete(handle_delete_permission),
        )
        .route(
            "/permissions/roles/{roleId}",
            post(handle_assign_permission_to_role),
        )
        .route(
            "/permissions/roles/{roleId}/permissions/{permissionId}",
            delete(handle_remove_permission_from_role),
        )
}

#[utoipa::path(
    get,
    path = "/permissions",
    operation_id = "list_permissions",
    tag = "Permissions",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<Vec<PermissionCatalogItemResponseDto>>), (status = 401), (status = 403))
)]
pub async fn handle_list_permissions(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
) -> Result<ApiResponse<Vec<PermissionCatalogItemResponseDto>>, AppError> {
    assert_permissions(&user, &["roles.read"])?;
    Ok(ApiResponse::ok(
        use_cases::list_permissions::execute(&state.pool).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/permissions",
    operation_id = "create_permission",
    tag = "Permissions",
    security(("bearer_auth" = [])),
    request_body = CreatePermissionDto,
    responses((status = 201, body = ApiResponse<PermissionItemResponseDto>), (status = 401), (status = 403), (status = 409))
)]
pub async fn handle_create_permission(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Json(dto): Json<CreatePermissionDto>,
) -> Result<ApiResponse<PermissionItemResponseDto>, AppError> {
    assert_permissions(&user, &["permissions.manage"])?;
    let permission = use_cases::create_permission::execute(&state.pool, &dto).await?;
    audit_change(&state, user, "permissions.create", &permission.id, None).await;
    Ok(ApiResponse::created(permission))
}

#[utoipa::path(
    post,
    path = "/permissions/sync",
    operation_id = "sync_permissions",
    tag = "Permissions",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<PermissionSyncResponseDto>), (status = 401), (status = 403))
)]
pub async fn handle_sync_permissions(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
) -> Result<ApiResponse<PermissionSyncResponseDto>, AppError> {
    assert_permissions(&user, &["permissions.manage"])?;
    let result = use_cases::sync_permissions::execute(&state.pool).await?;
    audit(
        &LocalAuditLog::new(state.pool.clone()),
        Some(user.user_id),
        "permissions.sync",
        None,
        None,
    )
    .await;
    Ok(ApiResponse::ok(result))
}

#[utoipa::path(
    patch,
    path = "/permissions/{id}",
    operation_id = "update_permission",
    tag = "Permissions",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Permission UUID")),
    request_body = UpdatePermissionDto,
    responses((status = 200, body = ApiResponse<PermissionItemResponseDto>), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_update_permission(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
    body: PatchBody<UpdatePermissionDto>,
) -> Result<ApiResponse<PermissionItemResponseDto>, AppError> {
    assert_permissions(&user, &["permissions.manage"])?;
    let permission = use_cases::update_permission::execute(&state.pool, id, &body.input).await?;
    let change = json!({ "fields": body.fields });
    audit_change(&state, user, "permissions.update", id, Some(change)).await;
    Ok(ApiResponse::ok(permission))
}

#[utoipa::path(
    delete,
    path = "/permissions/{id}",
    operation_id = "delete_permission",
    tag = "Permissions",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Permission UUID")),
    responses((status = 204), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_delete_permission(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["permissions.manage"])?;
    use_cases::delete_permission::execute(&state.pool, id).await?;
    audit_change(&state, user, "permissions.delete", id, None).await;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/permissions/roles/{roleId}",
    operation_id = "assign_permission_to_role",
    tag = "Permissions",
    security(("bearer_auth" = [])),
    params(("roleId" = Uuid, Path, description = "Role UUID")),
    request_body = AssignPermissionDto,
    responses((status = 204), (status = 401), (status = 403), (status = 404), (status = 409))
)]
pub async fn handle_assign_permission_to_role(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(role_id): Path<Uuid>,
    Json(dto): Json<AssignPermissionDto>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["permissions.manage"])?;
    add_change_detail("permissionId", dto.permission_id.to_string());
    use_cases::assign_permission::execute(&state.pool, role_id, dto.permission_id).await?;
    let change = json!({ "permissionId": dto.permission_id });
    audit_change(&state, user, "roles.add-permission", role_id, Some(change)).await;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/permissions/roles/{roleId}/permissions/{permissionId}",
    operation_id = "remove_permission_from_role",
    tag = "Permissions",
    security(("bearer_auth" = [])),
    params(
        ("roleId" = Uuid, Path, description = "Role UUID"),
        ("permissionId" = Uuid, Path, description = "Permission UUID")
    ),
    responses((status = 204), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_remove_permission_from_role(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path((role_id, permission_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["permissions.manage"])?;
    use_cases::remove_permission::execute(&state.pool, role_id, permission_id).await?;
    let change = json!({ "permissionId": permission_id });
    audit_change(
        &state,
        user,
        "roles.remove-permission",
        role_id,
        Some(change),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
