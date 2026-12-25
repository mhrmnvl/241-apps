use axum::Json;
use axum::extract::{Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::outgoing::domain::{OutgoingLetter, VoidOutgoingLetterInput};
use crate::modules::outgoing::use_cases::{duplicate_letter, issue_letter, void_letter};
use crate::state::CorrespondenceState;

#[utoipa::path(
    post,
    path = "/correspondence/outgoing-letters/{id}/issue",
    tag = "Correspondence Outgoing Letters",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<OutgoingLetter>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_issue_outgoing_letter(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<OutgoingLetter>, AppError> {
    assert_permissions(&user, &["correspondence-letters.create"])?;
    let issued = issue_letter::execute(&state, &user, id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(issued)).await)
}

#[utoipa::path(
    post,
    path = "/correspondence/outgoing-letters/{id}/void",
    tag = "Correspondence Outgoing Letters",
    params(("id" = Uuid, Path)),
    request_body = VoidOutgoingLetterInput,
    responses(
        (status = 200, body = ApiResponse<OutgoingLetter>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_void_outgoing_letter(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<VoidOutgoingLetterInput>,
) -> Result<ApiResponse<OutgoingLetter>, AppError> {
    assert_permissions(&user, &["correspondence-letters.void"])?;
    let voided = void_letter::execute(&state, &user, id, input).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(voided)).await)
}

#[utoipa::path(
    post,
    path = "/correspondence/outgoing-letters/{id}/duplicate",
    tag = "Correspondence Outgoing Letters",
    params(("id" = Uuid, Path)),
    responses(
        (status = 201, body = ApiResponse<OutgoingLetter>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_duplicate_outgoing_letter(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<OutgoingLetter>, AppError> {
    assert_permissions(&user, &["correspondence-letters.create"])?;
    let duplicated = duplicate_letter::execute(&state, &user, id).await?;
    Ok(with_actor_names(&state, ApiResponse::created(duplicated)).await)
}
