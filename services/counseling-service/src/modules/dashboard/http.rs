use axum::Router;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use utoipa::OpenApi;
use uuid::Uuid;

use crate::modules::dashboard::dto::{
    AttentionStudentDto, CounselingDashboardSummaryDto, DashboardActivityItemDto,
    DashboardSummaryQuery, LetterTypeCountDto, StudentGuidanceProfileDto, StudentProfileCaseDto,
    StudentProfileGatePassDto, StudentProfileIncidentDto, StudentProfileLetterDto,
    StudentProfileQuery, StudentWarningHistoryItemDto,
};
use crate::modules::dashboard::use_cases::{profile, summary};
use crate::state::CounselingState;

#[derive(OpenApi)]
#[openapi(
    paths(handle_dashboard_summary, handle_student_profile,),
    components(schemas(
        LetterTypeCountDto,
        DashboardActivityItemDto,
        AttentionStudentDto,
        CounselingDashboardSummaryDto,
        StudentWarningHistoryItemDto,
        StudentProfileIncidentDto,
        StudentProfileCaseDto,
        StudentProfileLetterDto,
        StudentProfileGatePassDto,
        StudentGuidanceProfileDto,
    ))
)]
pub(crate) struct DashboardApi;

pub(crate) fn router() -> Router<CounselingState> {
    Router::new()
        .route(
            "/counseling-dashboard/summary",
            get(handle_dashboard_summary),
        )
        .route(
            "/counseling-students/{studentId}/profile",
            get(handle_student_profile),
        )
}

#[utoipa::path(
    get,
    path = "/counseling-dashboard/summary",
    tag = "Counseling Dashboard",
    params(DashboardSummaryQuery),
    responses(
        (status = 200, body = ApiResponse<CounselingDashboardSummaryDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_dashboard_summary(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Query(query): Query<DashboardSummaryQuery>,
) -> Result<ApiResponse<CounselingDashboardSummaryDto>, AppError> {
    assert_permissions(&user, &["counseling-dashboard.read"])?;
    Ok(ApiResponse::ok(
        summary::execute(&state, query.semester_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/counseling-students/{studentId}/profile",
    tag = "Counseling Dashboard",
    params(("studentId" = Uuid, Path), StudentProfileQuery),
    responses(
        (status = 200, body = ApiResponse<StudentGuidanceProfileDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_student_profile(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(student_id): Path<Uuid>,
    Query(query): Query<StudentProfileQuery>,
) -> Result<ApiResponse<StudentGuidanceProfileDto>, AppError> {
    assert_permissions(&user, &["counseling-dashboard.read"])?;
    Ok(ApiResponse::ok(
        profile::execute(&state, student_id, query.semester_id).await?,
    ))
}
