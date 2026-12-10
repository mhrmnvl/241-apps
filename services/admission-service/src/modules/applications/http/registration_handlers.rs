use axum::Json;
use axum::extract::{Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::applicant::{
    ApplicationDetailDto, RegisterApplicantInput, RegisteredApplicantDto,
    UpdateMyApplicationRequest, register_applicant, submit_application_by_id,
    update_application_by_id,
};
use crate::modules::applications::domain::dto::AdminRegisterApplicantRequest;
use crate::state::AdmissionState;

#[utoipa::path(
    post,
    path = "/admissions/applications",
    tag = "Admission — Admin Registration",
    request_body = AdminRegisterApplicantRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<RegisteredApplicantDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_admin_register(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Json(body): Json<AdminRegisterApplicantRequest>,
) -> Result<ApiResponse<RegisteredApplicantDto>, AppError> {
    assert_permissions(&user, &["admissions.create"])?;
    let input = RegisterApplicantInput {
        full_name: body.full_name,
        email: body.email,
        phone: body.phone,
        password: body.password,
        password_confirm: body.password_confirm,
        wave_id: Some(body.wave_id),
        admission_type: body.admission_type,
        target_grade_id: body.target_grade_id,
    };
    Ok(ApiResponse::created(
        register_applicant(&state, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/admissions/applications/{id}/form",
    tag = "Admission — Admin Registration",
    params(("id" = Uuid, Path, description = "Application ID")),
    request_body = UpdateMyApplicationRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<ApplicationDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_admin_update_form(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateMyApplicationRequest>,
) -> Result<ApiResponse<ApplicationDetailDto>, AppError> {
    assert_permissions(&user, &["admissions.create"])?;
    Ok(ApiResponse::ok(
        update_application_by_id(&state, id, body).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/admissions/applications/{id}/submit",
    tag = "Admission — Admin Registration",
    params(("id" = Uuid, Path, description = "Application ID")),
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
pub(crate) async fn handle_admin_submit(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ApplicationDetailDto>, AppError> {
    assert_permissions(&user, &["admissions.create"])?;
    Ok(ApiResponse::created(
        submit_application_by_id(&state, id).await?,
    ))
}
