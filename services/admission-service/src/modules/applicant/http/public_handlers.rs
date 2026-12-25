use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use crate::modules::applicant::domain::dto::{
    AdmissionGradeDto, PublicRegisterApplicantRequest, RegisterApplicantInput,
    RegisteredApplicantDto,
};
use crate::modules::applicant::use_cases::{grades, register};
use crate::shared::rate_limit::OptionalPeerIp;
use crate::state::AdmissionState;

#[utoipa::path(
    get,
    path = "/admissions/grades",
    tag = "Admission — Public",
    security(()),
    responses(
        (status = 200, body = ApiResponse<Vec<AdmissionGradeDto>>),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_grades(
    State(state): State<AdmissionState>,
) -> Result<ApiResponse<Vec<AdmissionGradeDto>>, AppError> {
    Ok(ApiResponse::ok(grades::execute(&state).await?))
}

#[utoipa::path(
    post,
    path = "/admissions/register",
    tag = "Admission — Public",
    request_body = PublicRegisterApplicantRequest,
    security(()),
    responses(
        (status = 201, body = ApiResponse<RegisteredApplicantDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 429, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_register(
    State(state): State<AdmissionState>,
    OptionalPeerIp(peer_ip): OptionalPeerIp,
    headers: HeaderMap,
    Json(body): Json<PublicRegisterApplicantRequest>,
) -> Response {
    if let Err(resp) = state.register_rate_limiter.check(&headers, peer_ip) {
        return resp;
    }
    let input = RegisterApplicantInput {
        full_name: body.full_name,
        email: body.email,
        phone: body.phone,
        password: body.password,
        password_confirm: body.password_confirm,
        wave_id: None,
        admission_type: body.admission_type,
        target_grade_id: body.target_grade_id,
    };
    match register::register_applicant(&state, input).await {
        Ok(registered) => ApiResponse::created(registered).into_response(),
        Err(err) => err.into_response(),
    }
}
