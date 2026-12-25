use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::incoming::domain::{
    CreateDispositionInput, DispositionDto, UpdateDispositionInput,
};
use crate::modules::incoming::use_cases::{
    create_disposition, delete_disposition, update_disposition,
};
use crate::state::CorrespondenceState;

#[utoipa::path(
    post,
    path = "/correspondence/incoming-letters/{id}/dispositions",
    tag = "Correspondence Dispositions",
    params(("id" = Uuid, Path)),
    request_body = CreateDispositionInput,
    responses(
        (status = 201, body = ApiResponse<DispositionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_disposition(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(incoming_letter_id): Path<Uuid>,
    Json(input): Json<CreateDispositionInput>,
) -> Result<ApiResponse<DispositionDto>, AppError> {
    assert_permissions(&user, &["correspondence-dispositions.manage"])?;
    let created = create_disposition::execute(&state, &user, incoming_letter_id, input).await?;
    Ok(with_actor_names(&state, ApiResponse::created(created)).await)
}

#[utoipa::path(
    patch,
    path = "/correspondence/dispositions/{id}",
    tag = "Correspondence Dispositions",
    params(("id" = Uuid, Path)),
    request_body = UpdateDispositionInput,
    responses(
        (status = 200, body = ApiResponse<DispositionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_disposition(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateDispositionInput>,
) -> Result<ApiResponse<DispositionDto>, AppError> {
    assert_permissions(&user, &["correspondence-dispositions.manage"])?;
    let updated = update_disposition::execute(&state, &user, id, input).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(updated)).await)
}

#[utoipa::path(
    delete,
    path = "/correspondence/dispositions/{id}",
    tag = "Correspondence Dispositions",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Disposition deleted"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_disposition(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["correspondence-dispositions.manage"])?;
    delete_disposition::execute(&state, &user, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
