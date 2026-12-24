use axum::Json;
use axum::extract::{Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use super::dtos::{
    AttendanceBulkResultDto, AttendanceSuggestionsDto, AttendanceTrendDto, ClassAttendanceRecapDto,
};
use super::http_dtos::{
    AttendanceRecapQuery, AttendanceSuggestionQuery, AttendanceTrendQuery,
    BulkUpsertAttendanceRequest, parse_classroom_ids,
};
use super::repo_bulk::BulkAttendanceUpsertItem;
use super::{use_cases, use_cases_reports};
use crate::state::AssessmentState;

#[utoipa::path(
    post,
    path = "/attendances/bulk",
    operation_id = "handle_bulk_upsert_attendances",
    tag = "Attendances",
    request_body = BulkUpsertAttendanceRequest,
    responses(
        (status = 201, body = ApiResponse<AttendanceBulkResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_bulk_upsert(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<BulkUpsertAttendanceRequest>,
) -> Result<ApiResponse<AttendanceBulkResultDto>, AppError> {
    assert_permissions(&user, &["attendances.manage"])?;
    let items: Vec<BulkAttendanceUpsertItem> = body
        .records
        .into_iter()
        .map(|row| BulkAttendanceUpsertItem {
            enrollment_id: row.enrollment_id,
            status: row.status,
            note: row.note,
        })
        .collect();
    let result =
        use_cases::bulk_upsert_attendances(&state, &body.date, body.schedule_id, items).await?;
    Ok(ApiResponse::created(result))
}

#[utoipa::path(
    get,
    path = "/attendances/recap",
    tag = "Attendances",
    params(AttendanceRecapQuery),
    responses(
        (status = 200, body = ApiResponse<ClassAttendanceRecapDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_recap(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<AttendanceRecapQuery>,
) -> Result<ApiResponse<ClassAttendanceRecapDto>, AppError> {
    assert_permissions(&user, &["attendances.read"])?;
    let recap = use_cases_reports::get_attendance_recap(
        &state,
        &parse_classroom_ids(&query.classroom_ids)?,
        query.semester_id,
        query.month,
        query.year,
    )
    .await?;
    Ok(ApiResponse::ok(recap))
}

#[utoipa::path(
    get,
    path = "/attendances/recap/trend",
    tag = "Attendances",
    params(AttendanceTrendQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<AttendanceTrendDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_trend(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<AttendanceTrendQuery>,
) -> Result<ApiResponse<Vec<AttendanceTrendDto>>, AppError> {
    assert_permissions(&user, &["attendances.read"])?;
    let classroom_ids = parse_classroom_ids(&query.classroom_ids)?;
    let points =
        use_cases_reports::get_attendance_trend(&state, &classroom_ids, query.semester_id).await?;
    Ok(ApiResponse::ok(points))
}

#[utoipa::path(
    get,
    path = "/attendances/suggestions",
    tag = "Attendances",
    params(AttendanceSuggestionQuery),
    responses(
        (status = 200, body = ApiResponse<AttendanceSuggestionsDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_suggestions(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<AttendanceSuggestionQuery>,
) -> Result<ApiResponse<AttendanceSuggestionsDto>, AppError> {
    assert_permissions(&user, &["attendances.read"])?;
    let result = use_cases_reports::get_attendance_suggestions(
        &state,
        query.classroom_id,
        query.semester_id,
        &query.date,
    )
    .await?;
    Ok(ApiResponse::ok(result))
}
