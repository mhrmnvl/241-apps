use axum::Json;
use axum::extract::State;
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;

use crate::error::ExamError;
use crate::modules::exam_rooms::dtos::{
    IssueSemesterNumbersRequest, IssueSemesterNumbersResponseDto, LookupParticipantNumbersRequest,
    LookupParticipantNumbersResponseDto,
};
use crate::modules::exam_rooms::use_cases;
use crate::state::ExamState;

const LOOKUP_PERMS: &[&str] = &[
    "exam-events.manage",
    "exam-events.read",
    "exam-grading.read",
    "exam-grading.read-all",
    "exam-grading.manage-all",
];

#[utoipa::path(
    post,
    path = "/exam-participant-numbers/issue",
    operation_id = "issue_semester_participant_numbers",
    tag = "Exam Participant Numbers",
    summary = "Issue the missing participant numbers of a semester",
    request_body = IssueSemesterNumbersRequest,
    responses(
        (status = 200, body = ApiResponse<IssueSemesterNumbersResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_issue_participant_numbers(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Json(req): Json<IssueSemesterNumbersRequest>,
) -> Result<ApiResponse<IssueSemesterNumbersResponseDto>, ExamError> {
    assert_permissions(&user, &["exam-events.manage"])?;
    let actor_id = user.user_uuid()?;
    let result =
        use_cases::participant_numbers::issue_semester_participant_numbers(&state, actor_id, req)
            .await?;
    Ok(ApiResponse::ok(result))
}

#[utoipa::path(
    post,
    path = "/exam-participant-numbers/lookup",
    tag = "Exam Participant Numbers",
    summary = "Participant numbers of many students in one semester",
    request_body = LookupParticipantNumbersRequest,
    responses(
        (status = 200, body = ApiResponse<LookupParticipantNumbersResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_lookup_participant_numbers(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Json(req): Json<LookupParticipantNumbersRequest>,
) -> Result<ApiResponse<LookupParticipantNumbersResponseDto>, ExamError> {
    assert_any_permission(&user, LOOKUP_PERMS)?;
    let result = use_cases::participant_numbers::lookup_participant_numbers(&state, req).await?;
    Ok(ApiResponse::ok(result))
}
