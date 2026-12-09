use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::templates::domain::{CreateTemplateInput, LetterTemplate, UpdateTemplateInput};
use crate::modules::templates::use_cases::{
    create_template, delete_template, duplicate_template, update_template,
};
use crate::state::CorrespondenceState;

#[utoipa::path(
    post,
    path = "/correspondence/templates",
    tag = "Correspondence Templates",
    request_body = CreateTemplateInput,
    responses(
        (status = 201, body = ApiResponse<LetterTemplate>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_template(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Json(input): Json<CreateTemplateInput>,
) -> Result<ApiResponse<LetterTemplate>, AppError> {
    assert_permissions(&user, &["correspondence-categories.manage"])?;
    let actor_id = user.user_uuid()?;
    let created = create_template::execute(&state, &user.user_id, actor_id, input).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/correspondence/templates/{id}",
    tag = "Correspondence Templates",
    params(("id" = Uuid, Path)),
    request_body = UpdateTemplateInput,
    responses(
        (status = 200, body = ApiResponse<LetterTemplate>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_template(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateTemplateInput>,
) -> Result<ApiResponse<LetterTemplate>, AppError> {
    assert_permissions(&user, &["correspondence-categories.manage"])?;
    let actor_id = user.user_uuid()?;
    let updated = update_template::execute(&state, &user.user_id, actor_id, id, input).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/correspondence/templates/{id}",
    tag = "Correspondence Templates",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Template surat berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_template(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["correspondence-categories.manage"])?;
    delete_template::execute(&state, &user.user_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/correspondence/templates/{id}/duplicate",
    tag = "Correspondence Templates",
    params(("id" = Uuid, Path)),
    responses(
        (status = 201, body = ApiResponse<LetterTemplate>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_duplicate_template(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<LetterTemplate>, AppError> {
    assert_permissions(&user, &["correspondence-categories.manage"])?;
    let actor_id = user.user_uuid()?;
    let duplicated = duplicate_template::execute(&state, &user.user_id, actor_id, id).await?;
    Ok(ApiResponse::created(duplicated))
}
