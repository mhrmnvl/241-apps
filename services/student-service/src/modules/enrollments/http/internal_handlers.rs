use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::enrollments::domain::{
    ActiveEnrollmentSummaryDto, EnrollmentIdsInput, RolloverEnrollmentsInput, RolloverResultDto,
    SearchEnrollmentsInput,
};
use crate::modules::enrollments::http::dto::{ActiveEnrollmentQuery, ByClassroomQuery};
use crate::modules::enrollments::use_cases::{internal, rollover};
use crate::state::StudentState;

#[utoipa::path(
    post,
    path = "/student-enrollments/search",
    tag = "Student Enrollments",
    request_body = SearchEnrollmentsInput,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<ActiveEnrollmentSummaryDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_search_enrollments(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Json(input): Json<SearchEnrollmentsInput>,
) -> Result<ApiResponse<Vec<ActiveEnrollmentSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(internal::search(&state, &input).await?))
}

#[utoipa::path(
    get,
    path = "/student-enrollments/active/by-student/{studentId}",
    tag = "Student Enrollments",
    params(("studentId" = Uuid, Path), ActiveEnrollmentQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Option<ActiveEnrollmentSummaryDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_active_enrollment(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Path(student_id): Path<Uuid>,
    Query(query): Query<ActiveEnrollmentQuery>,
) -> Result<ApiResponse<Option<ActiveEnrollmentSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::find_active_bare(&state, student_id, query.semester_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/student-enrollments/summary/{id}",
    tag = "Student Enrollments",
    params(("id" = Uuid, Path)),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Option<ActiveEnrollmentSummaryDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_enrollment_summary(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<Option<ActiveEnrollmentSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(internal::find_summary(&state, id).await?))
}

#[utoipa::path(
    get,
    path = "/student-enrollments/by-classroom/{classroomId}",
    tag = "Student Enrollments",
    params(("classroomId" = Uuid, Path), ByClassroomQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<ActiveEnrollmentSummaryDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_by_classroom(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Path(classroom_id): Path<Uuid>,
    Query(query): Query<ByClassroomQuery>,
) -> Result<ApiResponse<Vec<ActiveEnrollmentSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::list_by_classroom(
            &state,
            classroom_id,
            query.semester_id,
            query.limit,
            query.include_personal_data.unwrap_or(false),
        )
        .await?,
    ))
}

#[utoipa::path(
    post,
    path = "/student-enrollments/by-ids",
    tag = "Student Enrollments",
    request_body = EnrollmentIdsInput,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<ActiveEnrollmentSummaryDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_by_ids(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Json(input): Json<EnrollmentIdsInput>,
) -> Result<ApiResponse<Vec<ActiveEnrollmentSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::list_by_ids(&state, &input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/student-enrollments/rollover",
    tag = "Student Enrollments",
    request_body = RolloverEnrollmentsInput,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<RolloverResultDto>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_rollover_enrollments(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Json(input): Json<RolloverEnrollmentsInput>,
) -> Result<ApiResponse<RolloverResultDto>, AppError> {
    Ok(ApiResponse::ok(rollover::execute(&state, &input).await?))
}
