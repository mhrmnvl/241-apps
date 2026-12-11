use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::dtos::{
    CreateExamEventRequest, CreateExamRoomRequest, ExamEventDto, ExamEventQuery, ExamRoomDto,
    UpdateExamEventRequest,
};
use crate::modules::exam_rooms::use_cases;
use crate::state::ExamState;

const EVENT_LIST_PERMS: &[&str] = &[
    "exam-events.read",
    "exam-rooms.supervise",
    "exam-rooms.technician",
    "exam-rooms.read-all",
    "exam-rooms.manage-all",
    "exam-grading.read",
    "exam-grading.read-all",
    "exam-grading.manage-all",
];

const EVENT_VIEW_PERMS: &[&str] = &[
    "exam-events.read",
    "exam-rooms.supervise",
    "exam-rooms.technician",
    "exam-rooms.read-all",
    "exam-rooms.manage-all",
];

#[utoipa::path(
    get,
    path = "/exam-events",
    tag = "Exam Events",
    summary = "The exam events of a semester",
    params(ExamEventQuery),
    responses(
        (status = 200, body = PaginatedResponse<ExamEventDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_events(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Query(query): Query<ExamEventQuery>,
) -> Result<PaginatedResponse<ExamEventDto>, ExamError> {
    assert_any_permission(&user, EVENT_LIST_PERMS)?;
    let page = use_cases::events::list_events(&state, &user, query).await?;
    Ok(PaginatedResponse::new(
        page.data.into_iter().map(ExamEventDto::from).collect(),
        page.total,
        page.page,
        page.limit,
    ))
}

#[utoipa::path(
    post,
    path = "/exam-events",
    tag = "Exam Events",
    summary = "Create an exam event",
    request_body = CreateExamEventRequest,
    responses(
        (status = 201, body = ApiResponse<ExamEventDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 422, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_event(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Json(req): Json<CreateExamEventRequest>,
) -> Result<ApiResponse<ExamEventDto>, ExamError> {
    assert_permissions(&user, &["exam-events.manage"])?;
    let created = use_cases::events::create_event(&state, &user, req).await?;
    Ok(ApiResponse::created(ExamEventDto::from(created)))
}

#[utoipa::path(
    get,
    path = "/exam-events/{id}",
    tag = "Exam Events",
    summary = "One exam event",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ExamEventDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_event(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ExamEventDto>, ExamError> {
    assert_any_permission(&user, EVENT_VIEW_PERMS)?;
    let found = use_cases::events::get_event_for_user(&state, &user, id).await?;
    Ok(ApiResponse::ok(ExamEventDto::from(found)))
}

#[utoipa::path(
    patch,
    path = "/exam-events/{id}",
    tag = "Exam Events",
    summary = "Change an exam event",
    params(("id" = Uuid, Path)),
    request_body = UpdateExamEventRequest,
    responses(
        (status = 200, body = ApiResponse<ExamEventDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 422, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_event(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateExamEventRequest>,
) -> Result<ApiResponse<ExamEventDto>, ExamError> {
    assert_permissions(&user, &["exam-events.manage"])?;
    let updated = use_cases::events::update_event(&state, id, req).await?;
    Ok(ApiResponse::ok(ExamEventDto::from(updated)))
}

#[utoipa::path(
    get,
    path = "/exam-events/{id}/rooms",
    tag = "Exam Events",
    summary = "The rooms of an exam event",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<Vec<ExamRoomDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_event_rooms(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<Vec<ExamRoomDto>>, ExamError> {
    assert_any_permission(&user, EVENT_VIEW_PERMS)?;
    let rooms = use_cases::rooms::list_rooms_for_user(&state, &user, id).await?;
    Ok(ApiResponse::ok(
        rooms.into_iter().map(ExamRoomDto::from).collect(),
    ))
}

#[utoipa::path(
    post,
    path = "/exam-events/{id}/rooms",
    tag = "Exam Events",
    summary = "Add a room to an exam event",
    params(("id" = Uuid, Path)),
    request_body = CreateExamRoomRequest,
    responses(
        (status = 201, body = ApiResponse<ExamRoomDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_room(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<CreateExamRoomRequest>,
) -> Result<ApiResponse<ExamRoomDto>, ExamError> {
    assert_permissions(&user, &["exam-events.manage"])?;
    let room = use_cases::rooms::create_room(&state, id, req).await?;
    Ok(ApiResponse::created(ExamRoomDto::from(room)))
}
