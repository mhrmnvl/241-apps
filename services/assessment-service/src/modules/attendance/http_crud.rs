use axum::extract::{Path, Query, State};
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::pagination::PaginationParams;
use service_kit::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::access::{self, PERM_READ};
use super::dto::{AttendanceClassroomDto, AttendanceDto};
use super::http_dto::{AttendanceClassroomsQuery, AttendanceQuery};
use super::use_cases::{self, AttendanceListFilter};
use crate::state::AssessmentState;

fn query_to_filter(query: AttendanceQuery) -> (AttendanceListFilter, PaginationParams) {
    let filter = AttendanceListFilter {
        enrollment: query.enrollment_id,
        schedule: query.schedule_id,
        classroom: query.classroom_id,
        semester: query.semester_id,
        student: None,
        status: query.status,
        date: query.date,
    };
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    };
    (filter, page)
}

#[utoipa::path(
    get,
    path = "/attendances",
    tag = "Attendances",
    params(AttendanceQuery),
    responses(
        (status = 200, body = PaginatedResponse<AttendanceDto>),
    )
)]
pub(crate) async fn handle_list_attendances(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<AttendanceQuery>,
) -> Result<PaginatedResponse<AttendanceDto>, AppError> {
    assert_permissions(&user, &[PERM_READ])?;
    let (filter, params) = query_to_filter(query);
    let page = params.validated()?;
    let (data, total) = use_cases::list_attendances(&state, &user, &filter, page).await?;
    Ok(PaginatedResponse::new(data, total, page.page, page.limit))
}

#[utoipa::path(
    get,
    path = "/attendances/me",
    tag = "Attendances",
    params(AttendanceQuery),
    responses(
        (status = 200, body = PaginatedResponse<AttendanceDto>),
    )
)]
pub(crate) async fn handle_list_my_attendances(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<AttendanceQuery>,
) -> Result<PaginatedResponse<AttendanceDto>, AppError> {
    assert_permissions(&user, &["attendances.read-own"])?;
    let (filter, params) = query_to_filter(query);
    let page = params.validated()?;
    let (data, total) = use_cases::list_my_attendances(&state, &user, filter, page).await?;
    Ok(PaginatedResponse::new(data, total, page.page, page.limit))
}

#[utoipa::path(
    get,
    path = "/attendances/{id}",
    tag = "Attendances",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<AttendanceDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_get_attendance(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<AttendanceDto>, AppError> {
    assert_permissions(&user, &[PERM_READ])?;
    Ok(ApiResponse::ok(
        use_cases::get_attendance(&state, &user, id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/attendances/classrooms",
    operation_id = "handle_list_attendance_classrooms",
    tag = "Attendances",
    params(AttendanceClassroomsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<AttendanceClassroomDto>>),
    )
)]
pub(crate) async fn handle_list_classrooms(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<AttendanceClassroomsQuery>,
) -> Result<ApiResponse<Vec<AttendanceClassroomDto>>, AppError> {
    assert_permissions(&user, &[PERM_READ])?;
    let classrooms = access::list_classrooms(&state, &user, query.semester_id).await?;
    Ok(ApiResponse::ok(classrooms))
}
