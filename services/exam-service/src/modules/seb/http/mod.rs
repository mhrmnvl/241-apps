mod mutations;

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use utoipa::OpenApi;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::seb::domain::{
    ActiveSebConfigDto, CheckSebRequest, CheckSebResponseDto, CreateSebConfigForm,
    GenerateSebConfigRequest, SebConfigDto, SebProof, UpdateSebConfigRequest, validate_seb_proof,
};
use crate::modules::seb::use_cases;
use crate::state::ExamState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handle_list_seb_configs,
        handle_list_active_seb_configs,
        handle_check_seb,
        mutations::handle_create_seb_config,
        mutations::handle_generate_seb_config,
        mutations::handle_update_seb_config,
        mutations::handle_delete_seb_config,
        handle_download_public_seb_file
    ),
    components(schemas(
        SebConfigDto,
        ActiveSebConfigDto,
        CreateSebConfigForm,
        GenerateSebConfigRequest,
        UpdateSebConfigRequest,
        SebProof,
        CheckSebRequest,
        CheckSebResponseDto
    ))
)]
pub struct SebApi;

pub fn router() -> Router<ExamState> {
    Router::new()
        .route("/seb-configs", get(handle_list_seb_configs))
        .route("/seb-configs/active", get(handle_list_active_seb_configs))
        .route("/seb-configs/check", post(handle_check_seb))
        .route(
            "/seb-configs/generate",
            post(mutations::handle_generate_seb_config),
        )
        .route(
            "/seb-configs/{id}",
            patch(mutations::handle_update_seb_config).delete(mutations::handle_delete_seb_config),
        )
}

pub fn upload_router() -> Router<ExamState> {
    Router::new().route("/seb-configs", post(mutations::handle_create_seb_config))
}

pub fn public_router() -> Router<ExamState> {
    Router::new().route(
        "/public/seb-configs/{id}/file",
        get(handle_download_public_seb_file),
    )
}

#[utoipa::path(
    get,
    path = "/seb-configs",
    tag = "Safe Exam Browser",
    summary = "List Safe Exam Browser configurations",
    responses(
        (status = 200, body = ApiResponse<Vec<SebConfigDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_seb_configs(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
) -> Result<ApiResponse<Vec<SebConfigDto>>, ExamError> {
    assert_permissions(&user, &["exam-settings.manage"])?;
    let rows = use_cases::list(&state).await?;
    Ok(ApiResponse::ok(
        rows.into_iter().map(SebConfigDto::from).collect(),
    ))
}

#[utoipa::path(
    get,
    path = "/seb-configs/active",
    tag = "Safe Exam Browser",
    summary = "List active configurations for the student client",
    responses(
        (status = 200, body = ApiResponse<Vec<ActiveSebConfigDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_active_seb_configs(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
) -> Result<ApiResponse<Vec<ActiveSebConfigDto>>, ExamError> {
    assert_permissions(&user, &["exam-sessions.take"])?;
    let rows = use_cases::list_active(&state).await?;
    Ok(ApiResponse::ok(
        rows.into_iter().map(ActiveSebConfigDto::from).collect(),
    ))
}

#[utoipa::path(
    post,
    path = "/seb-configs/check",
    tag = "Safe Exam Browser",
    summary = "Check a Safe Exam Browser config key hash",
    request_body = CheckSebRequest,
    responses(
        (status = 200, body = ApiResponse<CheckSebResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_check_seb(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Json(body): Json<CheckSebRequest>,
) -> Result<ApiResponse<CheckSebResponseDto>, ExamError> {
    assert_permissions(&user, &["exam-settings.manage"])?;
    if let Some(ref proof) = body.seb {
        validate_seb_proof(proof)?;
    }
    let result = use_cases::verify_seb_proof(&state, body.seb.as_ref()).await?;
    Ok(ApiResponse::ok(CheckSebResponseDto::from(result)))
}

#[utoipa::path(
    get,
    path = "/public/seb-configs/{id}/file",
    tag = "Safe Exam Browser",
    summary = "Download an active .seb configuration file",
    security(()),
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, description = "The .seb file", content_type = "application/seb"),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_download_public_seb_file(
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<Response, ExamError> {
    let (_, stored) = use_cases::read_active_file(&state, id).await?;
    let content_length = HeaderValue::from(stored.bytes.len());
    Ok((
        StatusCode::OK,
        [
            (CONTENT_TYPE, HeaderValue::from_static("application/seb")),
            (CONTENT_LENGTH, content_length),
            (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            (CACHE_CONTROL, HeaderValue::from_static("no-store")),
        ],
        Body::from(stored.bytes),
    )
        .into_response())
}
