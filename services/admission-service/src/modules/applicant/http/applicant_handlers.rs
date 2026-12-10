use axum::Json;
use axum::extract::State;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use crate::modules::applicant::domain::dto::FormOptionsDto;
use crate::modules::applicant::domain::dto_detail::{ApplicationDetailDto, MyApplicationDto};
use crate::modules::applicant::domain::dto_request::UpdateMyApplicationRequest;
use crate::modules::applicant::use_cases::{ensure, form_options, get_my, submit, update};
use crate::state::AdmissionState;

#[utoipa::path(
    get,
    path = "/admissions/form-options",
    tag = "Admission — Applicant",
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<FormOptionsDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_form_options(
    _user: AuthenticatedUser,
    State(state): State<AdmissionState>,
) -> Result<ApiResponse<FormOptionsDto>, AppError> {
    Ok(ApiResponse::ok(form_options::execute(&state).await?))
}

#[utoipa::path(
    get,
    path = "/admissions/my-application",
    tag = "Admission — Applicant",
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<MyApplicationDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_my_application(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
) -> Result<ApiResponse<MyApplicationDto>, AppError> {
    assert_permissions(&user, &["admissions.apply"])?;
    let user_id = user.user_uuid()?;
    Ok(ApiResponse::ok(get_my::execute(&state, user_id).await?))
}

#[utoipa::path(
    post,
    path = "/admissions/my-application/ensure",
    tag = "Admission — Applicant",
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<MyApplicationDto>),
        (status = 201, body = ApiResponse<MyApplicationDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_ensure_my_application(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
) -> Result<ApiResponse<MyApplicationDto>, AppError> {
    assert_permissions(&user, &["admissions.apply"])?;
    let user_id = user.user_uuid()?;
    let (created, dto) = ensure::execute(&state, user_id).await?;
    if created {
        Ok(ApiResponse::created(dto))
    } else {
        Ok(ApiResponse::ok(dto))
    }
}

#[utoipa::path(
    patch,
    path = "/admissions/my-application",
    tag = "Admission — Applicant",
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
pub(crate) async fn handle_update_my_application(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Json(body): Json<UpdateMyApplicationRequest>,
) -> Result<ApiResponse<ApplicationDetailDto>, AppError> {
    assert_permissions(&user, &["admissions.apply"])?;
    let user_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        update::update_my_application(&state, user_id, body).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/admissions/my-application/submit",
    tag = "Admission — Applicant",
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
pub(crate) async fn handle_submit_my_application(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
) -> Result<ApiResponse<ApplicationDetailDto>, AppError> {
    assert_permissions(&user, &["admissions.apply"])?;
    let user_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        submit::submit_my_application(&state, user_id).await?,
    ))
}
