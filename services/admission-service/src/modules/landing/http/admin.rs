use axum::Json;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use crate::modules::landing::dto::{
    LandingDraftOverviewDto, LandingImageDto, LandingImageUploadForm, SaveLandingSectionRequest,
};
use crate::modules::landing::use_cases;
use crate::modules::landing::use_cases::upload_image::UploadLandingImageInput;
use crate::shared::upload::{extract_multipart_parts, map_multipart_rejection};
use crate::state::AdmissionState;

#[utoipa::path(
    get,
    path = "/admissions/landing/draft",
    tag = "Admission — Landing",
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<LandingDraftOverviewDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_landing_draft(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
) -> Result<ApiResponse<LandingDraftOverviewDto>, AppError> {
    assert_permissions(&user, &["admission-landing.read"])?;
    Ok(ApiResponse::ok(
        use_cases::get_landing::draft(&state).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/admissions/landing/sections/{key}",
    tag = "Admission — Landing",
    params(("key" = String, Path, description = "Section key (hero, life, info, steps, faq, stories, closing)")),
    request_body = SaveLandingSectionRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<LandingDraftOverviewDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_save_landing_section(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(key): Path<String>,
    Json(body): Json<SaveLandingSectionRequest>,
) -> Result<ApiResponse<LandingDraftOverviewDto>, AppError> {
    assert_permissions(&user, &["admission-landing.update"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::save_section::execute(&state, actor_id, &key, body).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/admissions/landing/images",
    tag = "Admission — Landing",
    request_body(content = LandingImageUploadForm, content_type = "multipart/form-data"),
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<LandingImageDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_upload_landing_image(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<LandingImageDto>, AppError> {
    assert_permissions(&user, &["admission-landing.update"])?;
    let actor_id = user.user_uuid()?;
    let multipart = multipart.map_err(|err| map_multipart_rejection(&err))?;
    let mut parts = extract_multipart_parts(multipart).await?;
    let input = UploadLandingImageInput {
        purpose: parts.fields.remove("purpose").unwrap_or_default(),
        file: parts.file,
    };
    Ok(ApiResponse::created(
        use_cases::upload_image::execute(&state, actor_id, input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/admissions/landing/publish",
    tag = "Admission — Landing",
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<LandingDraftOverviewDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_publish_landing(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
) -> Result<ApiResponse<LandingDraftOverviewDto>, AppError> {
    assert_permissions(&user, &["admission-landing.publish"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::publish::execute(&state, actor_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/admissions/landing/discard",
    tag = "Admission — Landing",
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<LandingDraftOverviewDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_discard_landing(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
) -> Result<ApiResponse<LandingDraftOverviewDto>, AppError> {
    assert_permissions(&user, &["admission-landing.update"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::discard::execute(&state, actor_id).await?,
    ))
}
