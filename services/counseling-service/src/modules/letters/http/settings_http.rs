use axum::Json;
use axum::extract::{Multipart, Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::multipart::UploadFileForm;
use platform_core::response::ApiResponse;

use crate::modules::letters::domain::{
    LetterAssetKind, UpdateLetterCounterInput, UpdateLetterSettingsInput,
};
use crate::modules::letters::http::dto::LetterCountersQuery;
use crate::modules::letters::http::multipart::parse_single_file;
use crate::modules::letters::use_cases::settings;
use crate::modules::letters::use_cases::{LetterCounterDto, LetterSettingsDto};
use crate::state::CounselingState;

#[utoipa::path(
    get,
    path = "/counseling-letter-settings",
    tag = "Counseling Letter Settings",
    responses(
        (status = 200, body = ApiResponse<LetterSettingsDto>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_letter_settings(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
) -> Result<ApiResponse<LetterSettingsDto>, AppError> {
    assert_permissions(&user, &["counseling-letters.read"])?;
    Ok(ApiResponse::ok(settings::get_settings(&state).await?))
}

#[utoipa::path(
    put,
    path = "/counseling-letter-settings",
    tag = "Counseling Letter Settings",
    request_body = UpdateLetterSettingsInput,
    responses(
        (status = 200, body = ApiResponse<LetterSettingsDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_letter_settings(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Json(input): Json<UpdateLetterSettingsInput>,
) -> Result<ApiResponse<LetterSettingsDto>, AppError> {
    assert_permissions(&user, &["counseling-letters.settings"])?;
    let actor_uuid = user.user_uuid()?;
    let updated = settings::update_settings(&state, &user.user_id, actor_uuid, input).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    post,
    path = "/counseling-letter-settings/assets/{kind}",
    tag = "Counseling Letter Settings",
    params(("kind" = LetterAssetKind, Path)),
    request_body(content = UploadFileForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, body = ApiResponse<LetterSettingsDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_upload_letter_asset(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(kind): Path<LetterAssetKind>,
    multipart: Multipart,
) -> Result<ApiResponse<LetterSettingsDto>, AppError> {
    assert_permissions(&user, &["counseling-letters.settings"])?;
    let actor_uuid = user.user_uuid()?;
    let (file_name, bytes) = parse_single_file(multipart).await?;
    let updated =
        settings::upload_asset(&state, &user.user_id, actor_uuid, kind, &file_name, bytes).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    get,
    path = "/counseling-letter-settings/counters",
    tag = "Counseling Letter Settings",
    params(LetterCountersQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<LetterCounterDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_letter_counters(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Query(query): Query<LetterCountersQuery>,
) -> Result<ApiResponse<Vec<LetterCounterDto>>, AppError> {
    assert_permissions(&user, &["counseling-letters.settings"])?;
    Ok(ApiResponse::ok(
        settings::get_counters(&state, query.year).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/counseling-letter-settings/counters",
    tag = "Counseling Letter Settings",
    request_body = UpdateLetterCounterInput,
    responses(
        (status = 200, body = ApiResponse<LetterCounterDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_letter_counter(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Json(input): Json<UpdateLetterCounterInput>,
) -> Result<ApiResponse<LetterCounterDto>, AppError> {
    assert_permissions(&user, &["counseling-letters.settings"])?;
    let updated = settings::update_counter(&state, &user.user_id, input).await?;
    Ok(ApiResponse::ok(updated))
}
