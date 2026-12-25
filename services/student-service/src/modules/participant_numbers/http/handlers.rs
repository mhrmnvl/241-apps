use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::participant_numbers::domain::{
    IssueParticipantNumbersInput, IssueParticipantNumbersResult, LookupParticipantNumbersInput,
    ParticipantNumberDto, ParticipantNumberEntryDto,
};
use crate::modules::participant_numbers::http::dto::{ParticipantNumberQuery, parse_optional_uuid};
use crate::modules::participant_numbers::use_cases::{get, issue, lookup};
use crate::state::StudentState;

#[utoipa::path(
    get,
    path = "/students/me/participant-number",
    tag = "Students",
    responses(
        (status = 200, body = ApiResponse<ParticipantNumberDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_my_participant_number(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
) -> Result<ApiResponse<ParticipantNumberDto>, AppError> {
    assert_permissions(&user, &["students.read-own"])?;
    let user_id = user.user_uuid()?;
    let number = get::execute_me(&state.pool, user_id).await?;
    Ok(ApiResponse::ok(ParticipantNumberDto { number }))
}

#[utoipa::path(
    get,
    path = "/students/{id}/participant-number",
    tag = "Students",
    params(("id" = Uuid, Path), ParticipantNumberQuery),
    responses(
        (status = 200, body = ApiResponse<ParticipantNumberDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_student_participant_number(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
    Query(query): Query<ParticipantNumberQuery>,
) -> Result<ApiResponse<ParticipantNumberDto>, AppError> {
    assert_permissions(&user, &["students.read"])?;
    let semester_id = parse_optional_uuid(query.semester_id.as_deref(), "semesterId")?;
    let number = get::execute(&state.pool, id, semester_id).await?;
    Ok(ApiResponse::ok(ParticipantNumberDto { number }))
}

#[utoipa::path(
    get,
    path = "/students/by-id/{studentId}/participant-number",
    tag = "Students",
    params(("studentId" = Uuid, Path), ParticipantNumberQuery),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<ParticipantNumberDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_internal_participant_number(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Path(student_id): Path<Uuid>,
    Query(query): Query<ParticipantNumberQuery>,
) -> Result<ApiResponse<ParticipantNumberDto>, AppError> {
    let semester_id = parse_optional_uuid(query.semester_id.as_deref(), "semesterId")?;
    let number = get::execute(&state.pool, student_id, semester_id).await?;
    Ok(ApiResponse::ok(ParticipantNumberDto { number }))
}

#[utoipa::path(
    post,
    path = "/students/participant-numbers/issue",
    tag = "Students",
    request_body = IssueParticipantNumbersInput,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<IssueParticipantNumbersResult>),
        (status = 401, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 422, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_issue_participant_numbers(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Json(input): Json<IssueParticipantNumbersInput>,
) -> Result<ApiResponse<IssueParticipantNumbersResult>, AppError> {
    let result = issue::execute(&state, input.semester_id).await?;
    Ok(ApiResponse::ok(result))
}

#[utoipa::path(
    post,
    path = "/students/participant-numbers/lookup",
    tag = "Students",
    request_body = LookupParticipantNumbersInput,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<ParticipantNumberEntryDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_lookup_participant_numbers(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Json(input): Json<LookupParticipantNumbersInput>,
) -> Result<ApiResponse<Vec<ParticipantNumberEntryDto>>, AppError> {
    let entries = lookup::execute(&state.pool, &input).await?;
    Ok(ApiResponse::ok(entries))
}
