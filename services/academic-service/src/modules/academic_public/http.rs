use axum::Router;
use axum::extract::State;
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde::Serialize;
use service_kit::error::AppError;
use service_kit::provisioning::ProvisioningToken;
use service_kit::response::ApiResponse;
use utoipa::OpenApi;

use super::dto::{
    AcademicPublicExtracurricularDto, AcademicPublicGradeDto, AcademicPublicScheduleDto,
    AcademicPublicSubjectDto, AcademicPublicSubjectGroupDto, AcademicPublicSummaryDto,
    AcademicPublicYearDto,
};
use super::lists::{
    AcademicPublicAchievementDto, AcademicPublicCalendarEntryDto, AcademicPublicDayDto,
    AcademicPublicSlotDto, AcademicPublicTimetableDto,
};
use super::use_cases;
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handle_get_summary,
        handle_list_public_achievements,
        handle_get_public_timetable,
        handle_list_public_calendar,
    ),
    components(schemas(
        AcademicPublicYearDto,
        AcademicPublicSubjectDto,
        AcademicPublicSubjectGroupDto,
        AcademicPublicGradeDto,
        AcademicPublicExtracurricularDto,
        AcademicPublicScheduleDto,
        AcademicPublicAchievementDto,
        AcademicPublicCalendarEntryDto,
        AcademicPublicSlotDto,
        AcademicPublicDayDto,
        AcademicPublicTimetableDto,
        AcademicPublicSummaryDto,
    ))
)]
pub(crate) struct AcademicPublicApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route("/academic-public/summary", get(handle_get_summary))
        .route(
            "/academic-public/achievements",
            get(handle_list_public_achievements),
        )
        .route(
            "/academic-public/timetable",
            get(handle_get_public_timetable),
        )
        .route(
            "/academic-public/calendar",
            get(handle_list_public_calendar),
        )
}

#[utoipa::path(
    get,
    path = "/academic-public/summary",
    tag = "Academic Public",
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<AcademicPublicSummaryDto>),
    )
)]
pub(crate) async fn handle_get_summary(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
) -> Result<ApiResponse<AcademicPublicSummaryDto>, AppError> {
    Ok(ApiResponse::ok(use_cases::get_summary(&state.pool).await?))
}

#[utoipa::path(
    get,
    path = "/academic-public/achievements",
    tag = "Academic Public",
    security(()),
    responses((status = 200, body = ApiResponse<Vec<AcademicPublicAchievementDto>>))
)]
pub(crate) async fn handle_list_public_achievements(
    State(state): State<AcademicState>,
) -> Result<Response, AppError> {
    Ok(cached(use_cases::list_achievements(&state.pool).await?))
}

#[utoipa::path(
    get,
    path = "/academic-public/timetable",
    tag = "Academic Public",
    security(()),
    responses((status = 200, body = ApiResponse<Vec<AcademicPublicTimetableDto>>))
)]
pub(crate) async fn handle_get_public_timetable(
    State(state): State<AcademicState>,
) -> Result<Response, AppError> {
    Ok(cached(use_cases::list_timetable(&state.pool).await?))
}

#[utoipa::path(
    get,
    path = "/academic-public/calendar",
    tag = "Academic Public",
    security(()),
    responses((status = 200, body = ApiResponse<Vec<AcademicPublicCalendarEntryDto>>))
)]
pub(crate) async fn handle_list_public_calendar(
    State(state): State<AcademicState>,
) -> Result<Response, AppError> {
    Ok(cached(use_cases::list_calendar(&state.pool).await?))
}

fn cached<T: Serialize>(data: T) -> Response {
    (
        [(
            CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=60"),
        )],
        ApiResponse::ok(data),
    )
        .into_response()
}
