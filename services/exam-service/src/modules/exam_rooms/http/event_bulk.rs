use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse, Response};
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::dtos::{
    GenerateRoomSlotsResponseDto, GenerateSeatsRequest, GenerateSeatsResponseDto, PrintPackDto,
    PrintPackQuery, ResetCredentialsDto, ResetCredentialsRequest,
};
use crate::modules::exam_rooms::use_cases;
use crate::state::ExamState;

#[utoipa::path(
    get,
    path = "/exam-events/{id}/print-pack",
    tag = "Exam Events",
    summary = "The print pack of an exam event",
    params(("id" = Uuid, Path), PrintPackQuery),
    responses(
        (status = 200, body = ApiResponse<PrintPackDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_print_pack(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Query(query): Query<PrintPackQuery>,
) -> Result<ApiResponse<PrintPackDto>, ExamError> {
    assert_any_permission(&user, &["exam-events.manage", "exam-events.read"])?;
    let pack = use_cases::print_pack::get_print_pack(&state, id, query.room_id).await?;
    Ok(ApiResponse::ok(pack))
}

#[utoipa::path(
    post,
    path = "/exam-events/{id}/credentials/reset",
    tag = "Exam Events",
    summary = "Give every seated student of an event a new login password, shown once",
    params(("id" = Uuid, Path), PrintPackQuery),
    request_body = ResetCredentialsRequest,
    responses(
        (status = 200, body = ApiResponse<ResetCredentialsDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_reset_credentials(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Query(query): Query<PrintPackQuery>,
    Json(req): Json<ResetCredentialsRequest>,
) -> Result<Response, ExamError> {
    assert_permissions(&user, &["exam-events.manage"])?;
    let result = use_cases::reset_credentials::reset_event_credentials(
        &state,
        &user,
        id,
        query.room_id,
        req,
    )
    .await?;
    let mut response = ApiResponse::ok(result).into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response)
}

#[utoipa::path(
    post,
    path = "/exam-events/{id}/seats/generate",
    tag = "Exam Events",
    summary = "Plan the seats of an exam event; with mode apply, write them in place of the existing seats",
    params(("id" = Uuid, Path)),
    request_body = GenerateSeatsRequest,
    responses(
        (status = 200, body = ApiResponse<GenerateSeatsResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_generate_seats(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<GenerateSeatsRequest>,
) -> Result<ApiResponse<GenerateSeatsResponseDto>, ExamError> {
    assert_permissions(&user, &["exam-events.manage"])?;
    let result = use_cases::generate_seats::generate_seats(&state, id, req).await?;
    Ok(ApiResponse::ok(result))
}

#[utoipa::path(
    post,
    path = "/exam-events/{id}/supervisor-slots/generate",
    tag = "Exam Events",
    summary = "Create one empty supervisor slot per room and timetable window of an exam event",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<GenerateRoomSlotsResponseDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_generate_supervisor_slots(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<GenerateRoomSlotsResponseDto>, ExamError> {
    assert_permissions(&user, &["exam-events.manage"])?;
    let result = use_cases::supervisors::generate_supervisor_slots(&state, id).await?;
    Ok(ApiResponse::ok(result))
}
