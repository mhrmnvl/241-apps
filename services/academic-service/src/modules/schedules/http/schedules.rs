use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dto::ListSchedulesQuery;
use crate::modules::schedules::domain::schedule_dtos::{MySchedulesDto, ScheduleDto};
use crate::modules::schedules::domain::schedule_inputs::{
    CreateScheduleInput, ScheduleListFilter, UpdateScheduleInput,
};
use crate::modules::schedules::use_cases::{schedule_reads_uc, schedules_uc};
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/schedules",
    tag = "Schedules",
    params(ListSchedulesQuery),
    responses(
        (status = 200, body = PaginatedResponse<ScheduleDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_schedules(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ListSchedulesQuery>,
) -> Result<PaginatedResponse<ScheduleDto>, AppError> {
    assert_permissions(&user, &["schedules.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .normalize();
    let filter = ScheduleListFilter {
        teaching_assignment_id: query.teaching_assignment_id,
        day: query.day,
        time_slot_id: query.time_slot_id,
        semester_id: query.semester_id,
    };
    let res = schedule_reads_uc::list_paged(&state, &filter, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/schedules/me",
    tag = "Schedules",
    responses(
        (status = 200, body = ApiResponse<MySchedulesDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_my_schedules(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
) -> Result<ApiResponse<MySchedulesDto>, AppError> {
    assert_permissions(&user, &["schedules.read-own"])?;
    let user_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        schedule_reads_uc::get_mine(&state, user_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/schedules/classroom/{classroomId}",
    tag = "Schedules",
    params(("classroomId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<Vec<ScheduleDto>>),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_classroom_schedules(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(classroom_id): Path<Uuid>,
) -> Result<ApiResponse<Vec<ScheduleDto>>, AppError> {
    assert_permissions(&user, &["schedules.read"])?;
    Ok(ApiResponse::ok(
        schedule_reads_uc::list_by_classroom(&state, classroom_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/schedules/{id}",
    tag = "Schedules",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ScheduleDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_schedule(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ScheduleDto>, AppError> {
    assert_permissions(&user, &["schedules.read"])?;
    Ok(ApiResponse::ok(
        schedule_reads_uc::get_by_id(&state, id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/schedules",
    tag = "Schedules",
    request_body = CreateScheduleInput,
    responses(
        (status = 201, body = ApiResponse<ScheduleDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_schedule(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateScheduleInput>,
) -> Result<ApiResponse<ScheduleDto>, AppError> {
    assert_permissions(&user, &["schedules.create"])?;
    Ok(ApiResponse::created(
        schedules_uc::create(&state, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/schedules/{id}",
    tag = "Schedules",
    params(("id" = Uuid, Path)),
    request_body = UpdateScheduleInput,
    responses(
        (status = 200, body = ApiResponse<ScheduleDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_schedule(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateScheduleInput>,
) -> Result<ApiResponse<ScheduleDto>, AppError> {
    assert_permissions(&user, &["schedules.update"])?;
    Ok(ApiResponse::ok(
        schedules_uc::update(&state, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/schedules/{id}",
    tag = "Schedules",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Jadwal berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_schedule(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["schedules.delete"])?;
    schedules_uc::delete(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
