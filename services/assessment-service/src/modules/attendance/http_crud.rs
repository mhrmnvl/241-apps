use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dtos::AttendanceDto;
use super::http_dtos::AttendanceQuery;
use super::use_cases::{self, AttendanceListFilter};
use crate::shared::pagination::LocalPaginationParams;
use crate::state::AssessmentState;

fn query_to_filter(query: AttendanceQuery) -> (AttendanceListFilter, LocalPaginationParams) {
    let filter = AttendanceListFilter {
        enrollment: query.enrollment_id,
        schedule: query.schedule_id,
        classroom: query.classroom_id,
        semester: query.semester_id,
        student: None,
        status: query.status,
        date: query.date,
    };
    let page = LocalPaginationParams {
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
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_attendances(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<AttendanceQuery>,
) -> Result<PaginatedResponse<AttendanceDto>, AppError> {
    assert_permissions(&user, &["attendances.read"])?;
    let (filter, params) = query_to_filter(query);
    let page = params.normalize();
    let (data, total) = use_cases::list_attendances(&state, &filter, page).await?;
    Ok(PaginatedResponse::new(data, total, page.page, page.limit))
}

#[utoipa::path(
    get,
    path = "/attendances/me",
    tag = "Attendances",
    params(AttendanceQuery),
    responses(
        (status = 200, body = PaginatedResponse<AttendanceDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_my_attendances(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<AttendanceQuery>,
) -> Result<PaginatedResponse<AttendanceDto>, AppError> {
    assert_permissions(&user, &["attendances.read-own"])?;
    let (filter, params) = query_to_filter(query);
    let page = params.normalize();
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
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_attendance(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<AttendanceDto>, AppError> {
    assert_permissions(&user, &["attendances.read"])?;
    Ok(ApiResponse::ok(
        use_cases::get_attendance(&state, id).await?,
    ))
}
