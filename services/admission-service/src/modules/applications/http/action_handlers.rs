use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::profiles::with_actor_names;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::applicant::ApplicationDetailDto;
use crate::modules::applications::domain::dto::{
    AcceptApplicationRequest, EnrollApplicantRequest, EnrolledApplicationDto,
    RejectApplicationRequest, RequestRevisionRequest,
};
use crate::modules::applications::use_cases;
use crate::shared::http_utils::extract_bearer_token;
use crate::state::AdmissionState;

#[utoipa::path(
    post,
    path = "/admissions/applications/{id}/request-revision",
    tag = "Admission — Admin",
    params(("id" = Uuid, Path, description = "Application ID")),
    request_body = RequestRevisionRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<ApplicationDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_request_revision(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
    Json(body): Json<RequestRevisionRequest>,
) -> Result<ApiResponse<ApplicationDetailDto>, AppError> {
    assert_permissions(&user, &["admission-documents.verify"])?;
    let actor_id = user.user_uuid()?;
    let application =
        use_cases::request_revision::execute(&state, id, actor_id, &body.note).await?;
    Ok(with_actor_names(&state, ApiResponse::created(application)).await)
}

#[utoipa::path(
    post,
    path = "/admissions/applications/{id}/verify",
    tag = "Admission — Admin",
    params(("id" = Uuid, Path, description = "Application ID")),
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<ApplicationDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_verify_application(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ApplicationDetailDto>, AppError> {
    assert_permissions(&user, &["admission-documents.verify"])?;
    let admin_id = user.user_uuid()?;
    let application = use_cases::verify_app::execute(&state, id, admin_id).await?;
    Ok(with_actor_names(&state, ApiResponse::created(application)).await)
}

#[utoipa::path(
    post,
    path = "/admissions/applications/{id}/accept",
    tag = "Admission — Admin",
    params(("id" = Uuid, Path, description = "Application ID")),
    request_body = AcceptApplicationRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<ApplicationDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_accept_application(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
    body: Option<Json<AcceptApplicationRequest>>,
) -> Result<ApiResponse<ApplicationDetailDto>, AppError> {
    assert_permissions(&user, &["admission-decisions.decide"])?;
    let admin_id = user.user_uuid()?;
    let req = body.map_or_default(|Json(b)| b);
    let application =
        use_cases::accept::accept_application(&state, id, req.note.as_deref(), admin_id).await?;
    Ok(with_actor_names(&state, ApiResponse::created(application)).await)
}

#[utoipa::path(
    post,
    path = "/admissions/applications/{id}/reject",
    tag = "Admission — Admin",
    params(("id" = Uuid, Path, description = "Application ID")),
    request_body = RejectApplicationRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<ApplicationDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_reject_application(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
    Json(body): Json<RejectApplicationRequest>,
) -> Result<ApiResponse<ApplicationDetailDto>, AppError> {
    assert_permissions(&user, &["admission-decisions.decide"])?;
    let admin_id = user.user_uuid()?;
    let application =
        use_cases::reject::reject_application(&state, id, &body.reason, admin_id, false).await?;
    Ok(with_actor_names(&state, ApiResponse::created(application)).await)
}

#[utoipa::path(
    post,
    path = "/admissions/applications/{id}/enroll",
    tag = "Admission — Admin",
    params(("id" = Uuid, Path, description = "Application ID")),
    request_body = EnrollApplicantRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<EnrolledApplicationDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_enroll_applicant(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
    body: Option<Json<EnrollApplicantRequest>>,
) -> Result<ApiResponse<EnrolledApplicationDto>, AppError> {
    assert_permissions(&user, &["admission-enrollments.process"])?;
    let actor_id = user.user_uuid()?;
    let bearer = extract_bearer_token(&headers)
        .ok_or_else(|| AppError::unauthorized("ACCESS_TOKEN_REQUIRED"))?;
    let req = body.map_or_default(|Json(b)| b);
    Ok(ApiResponse::created(
        use_cases::enroll::enroll_applicant(&state, id, req, &bearer, actor_id).await?,
    ))
}
