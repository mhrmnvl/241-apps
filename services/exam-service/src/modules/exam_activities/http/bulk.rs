use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_any_permission;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::dtos::{
    ActivityReadinessDto, ActivityReadinessQuery, IssueParticipantNumbersResponseDto,
};
use crate::modules::exam_activities::use_cases;
use crate::state::ExamState;

const READINESS_PERMS: &[&str] = &[
    "exam-schedules.read",
    "exam-schedules.manage",
    "exam-schedules.manage-all",
    "exam-events.read",
];

const ISSUE_NUMBER_PERMS: &[&str] = &["exam-events.manage", "exam-schedules.manage-all"];

#[utoipa::path(
    get,
    path = "/exam-activities/readiness",
    tag = "Exam Activities",
    summary = "Check what is still missing before the activities of a day",
    params(ActivityReadinessQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<ActivityReadinessDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_readiness_of_day(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Query(query): Query<ActivityReadinessQuery>,
) -> Result<ApiResponse<Vec<ActivityReadinessDto>>, ExamError> {
    assert_any_permission(&user, READINESS_PERMS)?;
    let rows = use_cases::get_activity_readiness(&state, &user, query).await?;
    Ok(ApiResponse::ok(
        rows.into_iter().map(ActivityReadinessDto::from).collect(),
    ))
}

#[utoipa::path(
    post,
    path = "/exam-activities/{id}/participant-numbers/issue",
    operation_id = "issue_activity_participant_numbers",
    tag = "Exam Activities",
    summary = "Issue the participant numbers of the activity semester again",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<IssueParticipantNumbersResponseDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_issue_participant_numbers(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<IssueParticipantNumbersResponseDto>, ExamError> {
    assert_any_permission(&user, ISSUE_NUMBER_PERMS)?;
    let issued = use_cases::issue_participant_numbers(&state, id).await?;
    Ok(ApiResponse::ok(IssueParticipantNumbersResponseDto {
        issued,
    }))
}
