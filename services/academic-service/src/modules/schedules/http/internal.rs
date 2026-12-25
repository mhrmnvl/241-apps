use axum::Json;
use axum::extract::{Query, State};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;

use super::dto::{LessonsQuery, ScheduleIdsRequest};
use crate::modules::schedules::domain::schedule_dto::{ScheduleRefDto, TimetableLessonDto};
use crate::modules::schedules::use_cases::internal;
use crate::state::AcademicState;

#[utoipa::path(
    post,
    path = "/schedules/by-ids",
    operation_id = "handle_list_schedules_by_ids",
    tag = "Schedules Internal",
    request_body = ScheduleIdsRequest,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<ScheduleRefDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_by_ids(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Json(body): Json<ScheduleIdsRequest>,
) -> Result<ApiResponse<Vec<ScheduleRefDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::list_refs_by_ids(&state.pool, &body.ids).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/schedules/lessons",
    tag = "Schedules Internal",
    params(LessonsQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<TimetableLessonDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_lessons(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Query(query): Query<LessonsQuery>,
) -> Result<ApiResponse<Vec<TimetableLessonDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal::list_lessons(&state, query.day, query.classroom_id, query.employee_id).await?,
    ))
}
