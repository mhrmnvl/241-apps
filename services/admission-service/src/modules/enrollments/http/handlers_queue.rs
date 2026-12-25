use axum::Json;
use axum::extract::{Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use crate::modules::enrollments::domain::dto::{
    EnrollmentMetaDto, EnrollmentQueueQuery, EnrollmentRowDto,
};
use crate::modules::enrollments::domain::dto_nis::{
    LockNisRequest, NisLockDto, NisPreviewDto, NisPreviewQuery,
};
use crate::modules::enrollments::use_cases;
use crate::shared::response::QueueResponse;
use crate::state::AdmissionState;

#[utoipa::path(
    get,
    path = "/admissions/enrollments",
    operation_id = "handle_get_enrollments_queue",
    tag = "Admission — Enrollments",
    params(EnrollmentQueueQuery),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = QueueResponse<EnrollmentRowDto, EnrollmentMetaDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_queue(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Query(query): Query<EnrollmentQueueQuery>,
) -> Result<QueueResponse<EnrollmentRowDto, EnrollmentMetaDto>, AppError> {
    assert_permissions(&user, &["admission-enrollments.read"])?;
    use_cases::get_queue(&state, query).await
}

#[utoipa::path(
    get,
    path = "/admissions/enrollments/nis-preview",
    tag = "Admission — Enrollments",
    params(NisPreviewQuery),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<NisPreviewDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 422, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_preview_nis(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Query(query): Query<NisPreviewQuery>,
) -> Result<ApiResponse<NisPreviewDto>, AppError> {
    assert_permissions(&user, &["admission-enrollments.nis"])?;
    Ok(ApiResponse::ok(
        use_cases::preview_nis(&state, query.academic_year_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/admissions/enrollments/nis-lock",
    tag = "Admission — Enrollments",
    request_body = LockNisRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<NisLockDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 422, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_lock_nis(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Json(body): Json<LockNisRequest>,
) -> Result<ApiResponse<NisLockDto>, AppError> {
    assert_permissions(&user, &["admission-enrollments.nis"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::lock_nis(&state, actor_id, body).await?,
    ))
}
