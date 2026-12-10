pub(crate) mod dto;
pub(crate) mod handlers;

use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;

use crate::modules::participant_numbers::domain::{
    IssueParticipantNumbersInput, IssueParticipantNumbersResult, LookupParticipantNumbersInput,
    ParticipantNumberDto, ParticipantNumberEntryDto,
};
use crate::state::StudentState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::handle_get_my_participant_number,
        handlers::handle_get_student_participant_number,
        handlers::handle_get_internal_participant_number,
        handlers::handle_issue_participant_numbers,
        handlers::handle_lookup_participant_numbers,
    ),
    components(schemas(
        ParticipantNumberDto,
        ParticipantNumberEntryDto,
        IssueParticipantNumbersInput,
        IssueParticipantNumbersResult,
        LookupParticipantNumbersInput,
    ))
)]
pub struct ParticipantNumbersApi;

pub(crate) fn router() -> Router<StudentState> {
    Router::new()
        .route(
            "/students/me/participant-number",
            get(handlers::handle_get_my_participant_number),
        )
        .route(
            "/students/{id}/participant-number",
            get(handlers::handle_get_student_participant_number),
        )
        .route(
            "/students/by-id/{studentId}/participant-number",
            get(handlers::handle_get_internal_participant_number),
        )
        .route(
            "/students/participant-numbers/issue",
            post(handlers::handle_issue_participant_numbers),
        )
        .route(
            "/students/participant-numbers/lookup",
            post(handlers::handle_lookup_participant_numbers),
        )
}
