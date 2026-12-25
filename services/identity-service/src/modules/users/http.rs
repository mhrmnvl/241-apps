use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::users::domain::{
    CreateUserDto, ListUsersQuery, UpdateUserDto, UserPublicResponseDto, UserStatsResponseDto,
    UserWithRolesDto,
};
use crate::modules::users::use_cases;
use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    Router::new()
        .route("/users", get(handle_list_users).post(handle_create_user))
        .route(
            "/users/{id}/unlock",
            axum::routing::post(handle_unlock_user),
        )
        .route("/users/summary", get(handle_get_users_summary))
        .route(
            "/users/{id}",
            get(handle_get_user)
                .patch(handle_update_user)
                .delete(handle_delete_user),
        )
}

#[utoipa::path(
    get,
    path = "/users",
    operation_id = "list_users",
    tag = "Users",
    security(("bearer_auth" = [])),
    params(ListUsersQuery),
    responses((status = 200, body = PaginatedResponse<UserWithRolesDto>), (status = 401), (status = 403))
)]
pub async fn handle_list_users(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Query(query): Query<ListUsersQuery>,
) -> Result<PaginatedResponse<UserWithRolesDto>, AppError> {
    assert_permissions(&user, &["users.read"])?;
    let paging = query.pagination().validated()?;
    let (items, total) = use_cases::list_users::execute(&state.pool, &query).await?;
    Ok(PaginatedResponse::new(
        items,
        total,
        paging.page,
        paging.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/users/summary",
    operation_id = "get_users_summary",
    tag = "Users",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<UserStatsResponseDto>), (status = 401), (status = 403))
)]
pub async fn handle_get_users_summary(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
) -> Result<ApiResponse<UserStatsResponseDto>, AppError> {
    assert_permissions(&user, &["users.read"])?;
    Ok(ApiResponse::ok(
        use_cases::get_summary::execute(&state.pool).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/users",
    operation_id = "create_user",
    tag = "Users",
    security(("bearer_auth" = [])),
    request_body = CreateUserDto,
    responses(
        (status = 201, body = ApiResponse<UserPublicResponseDto>),
        (status = 401),
        (status = 403),
        (status = 409)
    )
)]
pub async fn handle_create_user(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Json(dto): Json<CreateUserDto>,
) -> Result<ApiResponse<UserPublicResponseDto>, AppError> {
    assert_permissions(&user, &["users.create"])?;
    Ok(ApiResponse::created(
        use_cases::create_user::execute(&state, &dto).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/users/{id}",
    operation_id = "get_user",
    tag = "Users",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "User UUID")),
    responses((status = 200, body = ApiResponse<UserWithRolesDto>), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_get_user(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<UserWithRolesDto>, AppError> {
    assert_permissions(&user, &["users.read"])?;
    Ok(ApiResponse::ok(
        use_cases::get_user::execute(&state.pool, id).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/users/{id}",
    operation_id = "update_user",
    tag = "Users",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "User UUID")),
    request_body = UpdateUserDto,
    responses(
        (status = 200, body = ApiResponse<UserPublicResponseDto>),
        (status = 401),
        (status = 403),
        (status = 404),
        (status = 409)
    )
)]
pub async fn handle_update_user(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
    Json(dto): Json<UpdateUserDto>,
) -> Result<ApiResponse<UserPublicResponseDto>, AppError> {
    assert_permissions(&user, &["users.update"])?;
    let caller_id = parse_caller_id(&user)?;
    Ok(ApiResponse::ok(
        use_cases::update_user::execute(&state, caller_id, id, &dto).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/users/{id}",
    operation_id = "delete_user",
    tag = "Users",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "User UUID")),
    responses((status = 204), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_delete_user(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["users.delete"])?;
    let caller_id = parse_caller_id(&user)?;
    use_cases::delete_user::execute(&state.pool, caller_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post, path = "/users/{id}/unlock", operation_id = "unlock_user", tag = "Users",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "User UUID")),
    responses((status = 204), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_unlock_user(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["users.update"])?;
    use_cases::unlock::execute(&state.pool, parse_caller_id(&user)?, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn parse_caller_id(user: &AuthenticatedUser) -> Result<Uuid, AppError> {
    Uuid::parse_str(&user.user_id).map_err(|_| AppError::unauthorized("INVALID_USER_ID"))
}
