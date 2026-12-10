use axum::Json;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::seb::domain::{
    CreateSebConfigForm, GenerateSebConfigRequest, SebConfigDto, UpdateSebConfigRequest,
};
use crate::modules::seb::use_cases::{create, mutate};
use crate::shared::multipart::extract_file_and_fields;
use crate::shared::upload_magic::SEB_CONFIG_MAX_BYTES;
use crate::state::ExamState;

const SEB_TOO_LARGE_MSG: &str = "Ukuran berkas maksimal 1 MB";
const SEB_REQUIRED_MSG: &str = "Berkas konfigurasi wajib dilampirkan";

fn map_rejection(err: &MultipartRejection) -> ExamError {
    if err.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return ExamError::payload_too_large(SEB_TOO_LARGE_MSG);
    }
    ExamError::bad_request_code(
        "INVALID_MULTIPART",
        format!("Data multipart tidak valid: {err}"),
    )
}

#[utoipa::path(
    post,
    path = "/seb-configs",
    tag = "Safe Exam Browser",
    summary = "Store a Safe Exam Browser configuration (.seb, 1 MB)",
    request_body(content = CreateSebConfigForm, content_type = "multipart/form-data"),
    responses(
        (status = 201, body = ApiResponse<SebConfigDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_seb_config(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<SebConfigDto>, ExamError> {
    assert_permissions(&user, &["exam-settings.manage"])?;
    let actor_id = user.user_uuid()?;
    let multipart = multipart.map_err(|err| map_rejection(&err))?;
    let (file, mut fields) = extract_file_and_fields(
        multipart,
        SEB_CONFIG_MAX_BYTES,
        SEB_TOO_LARGE_MSG,
        SEB_REQUIRED_MSG,
    )
    .await?;
    let name = fields.remove("name").unwrap_or_default();
    let config_key = fields.remove("configKey").unwrap_or_default();
    let created = create::create(
        &state,
        actor_id,
        create::CreateSebConfigInput {
            name,
            config_key,
            original_name: file.file_name,
            bytes: file.bytes,
        },
    )
    .await?;
    Ok(ApiResponse::created(SebConfigDto::from(created)))
}

#[utoipa::path(
    post,
    path = "/seb-configs/generate",
    tag = "Safe Exam Browser",
    summary = "Build a .seb that starts on the student exam list of the calling app and register its Config Key",
    request_body = GenerateSebConfigRequest,
    responses(
        (status = 201, body = ApiResponse<SebConfigDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_generate_seb_config(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    headers: HeaderMap,
    Json(body): Json<GenerateSebConfigRequest>,
) -> Result<ApiResponse<SebConfigDto>, ExamError> {
    assert_permissions(&user, &["exam-settings.manage"])?;
    let actor_id = user.user_uuid()?;
    let origin = headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok());
    let created = create::generate(&state, actor_id, origin, body.name, body.quit_password).await?;
    Ok(ApiResponse::created(SebConfigDto::from(created)))
}

#[utoipa::path(
    patch,
    path = "/seb-configs/{id}",
    tag = "Safe Exam Browser",
    summary = "Rename or activate/deactivate a configuration",
    params(("id" = Uuid, Path)),
    request_body = UpdateSebConfigRequest,
    responses(
        (status = 200, body = ApiResponse<SebConfigDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_seb_config(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateSebConfigRequest>,
) -> Result<ApiResponse<SebConfigDto>, ExamError> {
    assert_permissions(&user, &["exam-settings.manage"])?;
    let actor_id = user.user_uuid()?;
    let updated = mutate::update(&state, actor_id, id, body).await?;
    Ok(ApiResponse::ok(SebConfigDto::from(updated)))
}

#[utoipa::path(
    delete,
    path = "/seb-configs/{id}",
    tag = "Safe Exam Browser",
    summary = "Delete a configuration and its file",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Configuration deleted"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_seb_config(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ExamError> {
    assert_permissions(&user, &["exam-settings.manage"])?;
    let actor_id = user.user_uuid()?;
    mutate::delete(&state, actor_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
