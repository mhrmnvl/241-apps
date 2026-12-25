use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::enrollments::domain::dto::{
    PlacementDto, ProcessEnrollmentsDto, ProcessEnrollmentsRequest, SetPlacementRequest,
};
use crate::modules::enrollments::domain::dto_nis::{ComposeNisRequest, NisComposeDto};
use crate::modules::enrollments::use_cases;
use crate::shared::http_utils::extract_bearer_token;
use crate::state::AdmissionState;

#[utoipa::path(
    post,
    path = "/admissions/enrollments/nis",
    tag = "Admission — Enrollments",
    request_body = ComposeNisRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<NisComposeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 422, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_compose_nis(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    headers: HeaderMap,
    Json(body): Json<ComposeNisRequest>,
) -> Result<ApiResponse<NisComposeDto>, AppError> {
    assert_permissions(&user, &["admission-enrollments.nis"])?;
    let actor_id = user.user_uuid()?;
    let bearer = extract_bearer_token(&headers)
        .ok_or_else(|| AppError::unauthorized("ACCESS_TOKEN_REQUIRED"))?;
    Ok(ApiResponse::created(
        use_cases::compose_nis(&state, actor_id, &bearer, body).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/admissions/enrollments/process",
    tag = "Admission — Enrollments",
    request_body = ProcessEnrollmentsRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<ProcessEnrollmentsDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 422, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_process_enrollments(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    headers: HeaderMap,
    Json(body): Json<ProcessEnrollmentsRequest>,
) -> Result<ApiResponse<ProcessEnrollmentsDto>, AppError> {
    assert_permissions(&user, &["admission-enrollments.process"])?;
    let actor_id = user.user_uuid()?;
    let bearer = extract_bearer_token(&headers)
        .ok_or_else(|| AppError::unauthorized("ACCESS_TOKEN_REQUIRED"))?;
    Ok(ApiResponse::created(
        use_cases::process_enrollments(&state, actor_id, &bearer, body).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/admissions/enrollments/{applicationId}/placement",
    tag = "Admission — Enrollments",
    params(("applicationId" = Uuid, Path, description = "Application ID")),
    request_body = SetPlacementRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<PlacementDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 422, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_set_placement(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(application_id): Path<Uuid>,
    Json(body): Json<SetPlacementRequest>,
) -> Result<ApiResponse<PlacementDto>, AppError> {
    assert_permissions(&user, &["admission-enrollments.process"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::set_placement(&state, application_id, actor_id, body).await?,
    ))
}
