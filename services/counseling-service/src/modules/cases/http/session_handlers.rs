use axum::Json;
use axum::extract::{Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::cases::domain::{CreateSessionInput, UpdateSessionInput};
use crate::modules::cases::use_cases::{CounselingSessionDto, sessions};
use crate::state::CounselingState;

#[utoipa::path(
    get,
    path = "/counseling-cases/{id}/sessions",
    tag = "Counseling Sessions",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<Vec<CounselingSessionDto>>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_case_sessions(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<Vec<CounselingSessionDto>>, AppError> {
    assert_permissions(&user, &["counseling-sessions.read-sensitive"])?;
    Ok(ApiResponse::ok(sessions::list(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/counseling-cases/{id}/sessions",
    tag = "Counseling Sessions",
    params(("id" = Uuid, Path)),
    request_body = CreateSessionInput,
    responses(
        (status = 201, body = ApiResponse<CounselingSessionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_case_session(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
    Json(input): Json<CreateSessionInput>,
) -> Result<ApiResponse<CounselingSessionDto>, AppError> {
    assert_permissions(&user, &["counseling-sessions.manage"])?;
    let actor_uuid = user.user_uuid()?;
    let created = sessions::create(&state, &user.user_id, actor_uuid, id, input).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/counseling-cases/{id}/sessions/{sessionId}",
    tag = "Counseling Sessions",
    params(("id" = Uuid, Path), ("sessionId" = Uuid, Path)),
    request_body = UpdateSessionInput,
    responses(
        (status = 200, body = ApiResponse<CounselingSessionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_case_session(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path((id, session_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<UpdateSessionInput>,
) -> Result<ApiResponse<CounselingSessionDto>, AppError> {
    assert_permissions(&user, &["counseling-sessions.manage"])?;
    let updated = sessions::update(&state, &user.user_id, id, session_id, input).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/counseling-cases/{id}/sessions/{sessionId}",
    tag = "Counseling Sessions",
    params(("id" = Uuid, Path), ("sessionId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<bool>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_case_session(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path((id, session_id)): Path<(Uuid, Uuid)>,
) -> Result<ApiResponse<bool>, AppError> {
    assert_permissions(&user, &["counseling-sessions.manage"])?;
    sessions::delete(&state, &user.user_id, id, session_id).await?;
    Ok(ApiResponse::ok(true))
}
