use axum::Router;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::sessions::domain::AuthSessionResponseDto;
use crate::modules::sessions::use_cases;
use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    Router::new()
        .route("/sessions/users/{userId}", get(handle_list_user_sessions))
        .route("/sessions/{id}/revoke", post(handle_revoke_session))
        .route(
            "/sessions/users/{userId}/revoke-all",
            post(handle_revoke_all_user_sessions),
        )
}

#[utoipa::path(
    get,
    path = "/sessions/users/{userId}",
    operation_id = "list_user_sessions",
    tag = "Sessions",
    security(("bearer_auth" = [])),
    params(("userId" = Uuid, Path, description = "User UUID")),
    responses((status = 200, body = ApiResponse<Vec<AuthSessionResponseDto>>), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_list_user_sessions(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(user_id): Path<Uuid>,
) -> Result<ApiResponse<Vec<AuthSessionResponseDto>>, AppError> {
    assert_permissions(&user, &["sessions.read"])?;
    Ok(ApiResponse::ok(
        use_cases::list_user_sessions::execute(&state.pool, user_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/sessions/{id}/revoke",
    operation_id = "revoke_session",
    tag = "Sessions",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Session UUID")),
    responses((status = 204), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_revoke_session(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["sessions.create"])?;
    use_cases::revoke_session::execute(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/sessions/users/{userId}/revoke-all",
    operation_id = "revoke_all_user_sessions",
    tag = "Sessions",
    security(("bearer_auth" = [])),
    params(("userId" = Uuid, Path, description = "User UUID")),
    responses((status = 204), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_revoke_all_user_sessions(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(user_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["sessions.create"])?;
    use_cases::revoke_all_sessions::execute(&state.pool, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
