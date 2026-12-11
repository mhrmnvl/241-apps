use axum::extract::{Path, Query, State};
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::dtos::{
    AuditLogDto, ScheduleSessionDto, ScheduleSessionsQuery, SessionTimelineEntryDto,
};
use crate::modules::exam_sessions::use_cases;
use crate::state::ExamState;

const VIEW_PERMS: &[&str] = &[
    "exam-rooms.supervise",
    "exam-rooms.technician",
    "exam-rooms.read-all",
    "exam-rooms.manage-all",
];

#[utoipa::path(
    get,
    path = "/exam-schedules/{id}/sessions",
    tag = "Exam Sessions",
    summary = "The sessions students started for a schedule",
    params(("id" = Uuid, Path), ScheduleSessionsQuery),
    responses(
        (status = 200, body = PaginatedResponse<ScheduleSessionDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_schedule_sessions(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Query(query): Query<ScheduleSessionsQuery>,
) -> Result<PaginatedResponse<ScheduleSessionDto>, ExamError> {
    assert_permissions(&user, &["exam-sessions.read"])?;
    let page = use_cases::admin_read::list_schedule_sessions(&state, &user, id, query).await?;
    Ok(PaginatedResponse::new(
        page.data, page.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/exam-sessions/{id}/audit-logs",
    tag = "Exam Sessions",
    summary = "The recovery actions taken on this session",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<Vec<AuditLogDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_session_audit_logs(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<Vec<AuditLogDto>>, ExamError> {
    assert_any_permission(&user, VIEW_PERMS)?;
    let logs = use_cases::admin_read::list_session_audit_logs(&state, &user, id).await?;
    Ok(ApiResponse::ok(
        logs.into_iter().map(AuditLogDto::from).collect(),
    ))
}

#[utoipa::path(
    get,
    path = "/exam-sessions/{id}/timeline",
    tag = "Exam Sessions",
    summary = "The device events and recovery actions of one session, merged",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<Vec<SessionTimelineEntryDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_session_timeline(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<Vec<SessionTimelineEntryDto>>, ExamError> {
    assert_any_permission(&user, VIEW_PERMS)?;
    let rows = use_cases::admin_read::get_session_timeline(&state, &user, id).await?;
    Ok(ApiResponse::ok(
        rows.into_iter()
            .map(SessionTimelineEntryDto::from)
            .collect(),
    ))
}
