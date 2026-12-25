use axum::Json;
use axum::extract::{Path, State};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::enrollments::domain::{
    ClassroomCountDto, CountByClassroomsInput, CountBySemestersInput, EnrollmentCountDto,
    EnrollmentIdsInput, SemesterCountDto,
};
use crate::modules::enrollments::use_cases::internal;
use crate::state::StudentState;

#[utoipa::path(
    post,
    path = "/student-enrollments/count-by-classrooms",
    tag = "Student Enrollments",
    request_body = CountByClassroomsInput,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<ClassroomCountDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_count_by_classrooms(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Json(input): Json<CountByClassroomsInput>,
) -> Result<ApiResponse<Vec<ClassroomCountDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::count_by_classrooms(&state, &input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/student-enrollments/count-by-semesters",
    tag = "Student Enrollments",
    request_body = CountBySemestersInput,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<SemesterCountDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_count_by_semesters(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Json(input): Json<CountBySemestersInput>,
) -> Result<ApiResponse<Vec<SemesterCountDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::count_by_semesters(&state, &input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/student-enrollments/count-active",
    tag = "Student Enrollments",
    request_body = EnrollmentIdsInput,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<EnrollmentCountDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_count_active(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Json(input): Json<EnrollmentIdsInput>,
) -> Result<ApiResponse<EnrollmentCountDto>, AppError> {
    Ok(ApiResponse::ok(
        internal::count_active(&state, &input).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/student-enrollments/count-by-classroom/{classroomId}",
    tag = "Student Enrollments",
    params(("classroomId" = Uuid, Path)),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<EnrollmentCountDto>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_count_by_classroom(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Path(classroom_id): Path<Uuid>,
) -> Result<ApiResponse<EnrollmentCountDto>, AppError> {
    Ok(ApiResponse::ok(
        internal::count_by_classroom(&state, classroom_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/student-enrollments/count-by-semester/{semesterId}",
    tag = "Student Enrollments",
    params(("semesterId" = Uuid, Path)),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<EnrollmentCountDto>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_count_by_semester(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Path(semester_id): Path<Uuid>,
) -> Result<ApiResponse<EnrollmentCountDto>, AppError> {
    Ok(ApiResponse::ok(
        internal::count_by_semester(&state, semester_id).await?,
    ))
}
