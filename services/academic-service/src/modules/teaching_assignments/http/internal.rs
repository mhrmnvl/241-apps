use axum::Json;
use axum::extract::{Path, Query, State};
use service_kit::error::AppError;
use service_kit::provisioning::ProvisioningToken;
use service_kit::response::ApiResponse;
use uuid::Uuid;

use super::dto::{
    AcademicYearEmployeeIdsQuery, ClassroomSemesterQuery, EmployeeSemesterQuery,
    FindTeachingAssignmentQuery, TeachingAssignmentExistsQuery, TeachingAssignmentIdsRequest,
    UnscheduledAssignmentsQuery,
};
use crate::modules::teaching_assignments::domain::{
    AssignmentRemovalDto, RemoveEmptyAssignmentRequest, TeachingAssignmentDetailDto,
    TeachingAssignmentExistsDto, TeachingAssignmentRefDto, TeachingLoadDto,
    UnscheduledAssignmentDto,
};
use crate::modules::teaching_assignments::use_cases::internal;
use crate::state::AcademicState;

#[utoipa::path(
    post,
    path = "/teaching-assignments/by-ids",
    operation_id = "handle_list_teaching_assignments_by_ids",
    tag = "Teaching Assignments Internal",
    request_body = TeachingAssignmentIdsRequest,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<TeachingAssignmentDetailDto>>),
        (status = 503)
    )
)]
pub(crate) async fn handle_list_by_ids(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Json(body): Json<TeachingAssignmentIdsRequest>,
) -> Result<ApiResponse<Vec<TeachingAssignmentDetailDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::list_by_ids(&state, &body.ids).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/teaching-assignments/find",
    tag = "Teaching Assignments Internal",
    params(FindTeachingAssignmentQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Option<TeachingAssignmentRefDto>>),
    )
)]
pub(crate) async fn handle_find(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Query(query): Query<FindTeachingAssignmentQuery>,
) -> Result<ApiResponse<Option<TeachingAssignmentRefDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::find_ref(
            &state.pool,
            query.classroom_id,
            query.subject_id,
            query.semester_id,
        )
        .await?,
    ))
}

#[utoipa::path(
    get,
    path = "/teaching-assignments/by-employee",
    tag = "Teaching Assignments Internal",
    params(EmployeeSemesterQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<TeachingAssignmentDetailDto>>),
        (status = 503)
    )
)]
pub(crate) async fn handle_by_employee(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Query(query): Query<EmployeeSemesterQuery>,
) -> Result<ApiResponse<Vec<TeachingAssignmentDetailDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::list_by_employee(&state, query.employee_id, query.semester_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/teaching-assignments/by-classroom",
    tag = "Teaching Assignments Internal",
    params(ClassroomSemesterQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<TeachingAssignmentDetailDto>>),
        (status = 503)
    )
)]
pub(crate) async fn handle_by_classroom(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Query(query): Query<ClassroomSemesterQuery>,
) -> Result<ApiResponse<Vec<TeachingAssignmentDetailDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::list_by_classroom(&state, query.classroom_id, query.semester_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/teaching-assignments/employee-ids",
    tag = "Teaching Assignments Internal",
    params(AcademicYearEmployeeIdsQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<Uuid>>),
    )
)]
pub(crate) async fn handle_employee_ids(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Query(query): Query<AcademicYearEmployeeIdsQuery>,
) -> Result<ApiResponse<Vec<Uuid>>, AppError> {
    Ok(ApiResponse::ok(
        internal::list_employee_ids(&state.pool, query.academic_year_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/teaching-assignments/load",
    tag = "Teaching Assignments Internal",
    params(EmployeeSemesterQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<TeachingLoadDto>),
    )
)]
pub(crate) async fn handle_load(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Query(query): Query<EmployeeSemesterQuery>,
) -> Result<ApiResponse<TeachingLoadDto>, AppError> {
    Ok(ApiResponse::ok(
        internal::summarize_load(&state.pool, query.employee_id, query.semester_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/teaching-assignments/{id}/exists",
    tag = "Teaching Assignments Internal",
    params(("id" = Uuid, Path), TeachingAssignmentExistsQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<TeachingAssignmentExistsDto>),
    )
)]
pub(crate) async fn handle_exists(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Query(query): Query<TeachingAssignmentExistsQuery>,
) -> Result<ApiResponse<TeachingAssignmentExistsDto>, AppError> {
    Ok(ApiResponse::ok(
        internal::exists(&state.pool, id, query.employee_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/teaching-assignments/unscheduled",
    tag = "Teaching Assignments Internal",
    params(UnscheduledAssignmentsQuery),
    security(("provisioningToken" = [])),
    responses((status = 200, body = ApiResponse<Vec<UnscheduledAssignmentDto>>), (status = 503))
)]
pub(crate) async fn handle_list_unscheduled_assignments(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Query(query): Query<UnscheduledAssignmentsQuery>,
) -> Result<ApiResponse<Vec<UnscheduledAssignmentDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::list_unscheduled(&state, query.semester_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/teaching-assignments/{id}/remove-empty",
    tag = "Teaching Assignments Internal",
    params(("id" = Uuid, Path)),
    request_body = RemoveEmptyAssignmentRequest,
    security(("provisioningToken" = [])),
    responses((status = 200, body = ApiResponse<AssignmentRemovalDto>))
)]
pub(crate) async fn handle_remove_empty_assignment(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<RemoveEmptyAssignmentRequest>,
) -> Result<ApiResponse<AssignmentRemovalDto>, AppError> {
    Ok(ApiResponse::ok(
        internal::remove_empty(&state.pool, id, &input).await?,
    ))
}
