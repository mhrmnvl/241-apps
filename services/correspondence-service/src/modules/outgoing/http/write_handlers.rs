use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::outgoing::domain::{
    CreateOutgoingLetterInput, OutgoingLetter, ReserveOutgoingLetterInput,
    UpdateOutgoingLetterInput,
};
use crate::modules::outgoing::use_cases::{
    create_letter, delete_letter, reserve_letter, update_letter,
};
use crate::state::CorrespondenceState;

#[utoipa::path(
    post,
    path = "/correspondence/outgoing-letters",
    tag = "Correspondence Outgoing Letters",
    request_body = CreateOutgoingLetterInput,
    responses(
        (status = 201, body = ApiResponse<OutgoingLetter>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_outgoing_letter(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Json(input): Json<CreateOutgoingLetterInput>,
) -> Result<ApiResponse<OutgoingLetter>, AppError> {
    assert_permissions(&user, &["correspondence-letters.create"])?;
    let created = create_letter::execute(&state, &user, input).await?;
    Ok(with_actor_names(&state, ApiResponse::created(created)).await)
}

#[utoipa::path(
    post,
    path = "/correspondence/outgoing-letters/reserve",
    tag = "Correspondence Outgoing Letters",
    request_body = ReserveOutgoingLetterInput,
    responses(
        (status = 201, body = ApiResponse<OutgoingLetter>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_reserve_outgoing_letter(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Json(input): Json<ReserveOutgoingLetterInput>,
) -> Result<ApiResponse<OutgoingLetter>, AppError> {
    assert_permissions(&user, &["correspondence-letters.create"])?;
    let reserved = reserve_letter::execute(&state, &user, input).await?;
    Ok(with_actor_names(&state, ApiResponse::created(reserved)).await)
}

#[utoipa::path(
    patch,
    path = "/correspondence/outgoing-letters/{id}",
    tag = "Correspondence Outgoing Letters",
    params(("id" = Uuid, Path)),
    request_body = UpdateOutgoingLetterInput,
    responses(
        (status = 200, body = ApiResponse<OutgoingLetter>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_outgoing_letter(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateOutgoingLetterInput>,
) -> Result<ApiResponse<OutgoingLetter>, AppError> {
    assert_permissions(&user, &["correspondence-letters.update"])?;
    let updated = update_letter::execute(&state, &user, id, input).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(updated)).await)
}

#[utoipa::path(
    delete,
    path = "/correspondence/outgoing-letters/{id}",
    tag = "Correspondence Outgoing Letters",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Outgoing letter draft deleted"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_outgoing_letter(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["correspondence-letters.delete"])?;
    delete_letter::execute(&state, &user, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
