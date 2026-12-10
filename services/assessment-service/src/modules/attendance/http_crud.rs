use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dtos::AttendanceDto;
use super::http_dtos::{AttendanceQuery, CreateAttendanceRequest, UpdateAttendanceRequest};
use super::use_cases::{self, AttendanceListFilter, CreateAttendanceCmd};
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

#[utoipa::path(
    post,
    path = "/attendances",
    tag = "Attendances",
    request_body = CreateAttendanceRequest,
    responses(
        (status = 201, body = ApiResponse<AttendanceDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_attendance(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<CreateAttendanceRequest>,
) -> Result<ApiResponse<AttendanceDto>, AppError> {
    assert_permissions(&user, &["attendances.manage"])?;
    let row = use_cases::create_attendance(
        &state,
        CreateAttendanceCmd {
            enrollment_id: body.enrollment_id,
            schedule_id: body.schedule_id,
            date: body.date,
            status: body.status,
            note: body.note,
        },
    )
    .await?;
    Ok(ApiResponse::created(row))
}

#[utoipa::path(
    patch,
    path = "/attendances/{id}",
    tag = "Attendances",
    params(("id" = Uuid, Path)),
    request_body = UpdateAttendanceRequest,
    responses(
        (status = 200, body = ApiResponse<AttendanceDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_attendance(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateAttendanceRequest>,
) -> Result<ApiResponse<AttendanceDto>, AppError> {
    assert_permissions(&user, &["attendances.update"])?;
    Ok(ApiResponse::ok(
        use_cases::update_attendance(&state, id, body.status, body.note).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/attendances/{id}",
    tag = "Attendances",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_attendance(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["attendances.delete"])?;
    use_cases::delete_attendance(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
