use axum::extract::{Path, Query, State};
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::pagination::PaginationParams;
use service_kit::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dto::{ClassroomSchedulesQuery, ListSchedulesQuery};
use crate::modules::schedules::domain::schedule_dto::{MySchedulesDto, ScheduleDto};
use crate::modules::schedules::domain::schedule_inputs::ScheduleListFilter;
use crate::modules::schedules::use_cases::schedule_reads;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/schedules",
    tag = "Schedules",
    params(ListSchedulesQuery),
    responses(
        (status = 200, body = PaginatedResponse<ScheduleDto>),
        (status = 503)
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
    .validated()?;
    let filter = ScheduleListFilter {
        teaching_assignment_id: query.teaching_assignment_id,
        day: query.day,
        time_slot_id: query.time_slot_id,
        semester_id: query.semester_id,
    };
    let res = schedule_reads::list_paged(&state, &filter, page).await?;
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
        (status = 503)
    )
)]
pub(crate) async fn handle_get_my_schedules(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
) -> Result<ApiResponse<MySchedulesDto>, AppError> {
    assert_permissions(&user, &["schedules.read-own"])?;
    let user_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        schedule_reads::get_mine(&state, user_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/schedules/by-classroom/{classroomId}",
    tag = "Schedules",
    params(("classroomId" = Uuid, Path), ClassroomSchedulesQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<ScheduleDto>>),
        (status = 503)
    )
)]
pub(crate) async fn handle_list_classroom_schedules(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(classroom_id): Path<Uuid>,
    Query(query): Query<ClassroomSchedulesQuery>,
) -> Result<ApiResponse<Vec<ScheduleDto>>, AppError> {
    assert_permissions(&user, &["schedules.read"])?;
    Ok(ApiResponse::ok(
        schedule_reads::list_by_classroom(&state, classroom_id, query.semester_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/schedules/{id}",
    tag = "Schedules",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ScheduleDto>),
        (status = 404),
        (status = 503)
    )
)]
pub(crate) async fn handle_get_schedule(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ScheduleDto>, AppError> {
    assert_permissions(&user, &["schedules.read"])?;
    Ok(ApiResponse::ok(
        schedule_reads::get_by_id(&state, id).await?,
    ))
}
