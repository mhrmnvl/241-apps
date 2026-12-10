use axum::Router;
use axum::extract::State;
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use utoipa::OpenApi;

use super::dtos::{
    DashboardAttendanceRecapDto, DashboardClassroomDto, DashboardLessonDto, DashboardReportCardDto,
    DashboardScoreDto, DashboardSemesterDto, DashboardSupervisedClassroomDto,
    DashboardTeachingLoadDto, DashboardTodayDto, DashboardUngradedAssessmentDto,
    InstitutionAttendanceTodayDto, InstitutionDashboardDto, InstitutionExamScoresDto,
    MyDashboardDto, MyEmployeeDashboardDto, MyStudentDashboardDto, ScoreCompletenessDto,
};
use super::use_cases;
use crate::state::AssessmentState;

#[derive(OpenApi)]
#[openapi(
    paths(handle_my_dashboard, handle_institution_dashboard),
    components(schemas(
        DashboardSemesterDto,
        DashboardTodayDto,
        DashboardClassroomDto,
        DashboardLessonDto,
        DashboardAttendanceRecapDto,
        DashboardScoreDto,
        DashboardReportCardDto,
        DashboardTeachingLoadDto,
        DashboardSupervisedClassroomDto,
        DashboardUngradedAssessmentDto,
        MyStudentDashboardDto,
        MyEmployeeDashboardDto,
        MyDashboardDto,
        ScoreCompletenessDto,
        InstitutionAttendanceTodayDto,
        InstitutionExamScoresDto,
        InstitutionDashboardDto,
    ))
)]
pub(crate) struct DashboardsApi;

pub(crate) fn router() -> Router<AssessmentState> {
    Router::new().route("/dashboards/me", get(handle_my_dashboard))
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    Router::new().route("/dashboards/institution", get(handle_institution_dashboard))
}

#[utoipa::path(
    get,
    path = "/dashboards/me",
    tag = "Dashboards",
    responses(
        (status = 200, body = ApiResponse<MyDashboardDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_my_dashboard(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
) -> Result<ApiResponse<MyDashboardDto>, AppError> {
    assert_permissions(&user, &["dashboards.read-own"])?;
    let user_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::get_my_dashboard(&state, user_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/dashboards/institution",
    tag = "Dashboards",
    responses(
        (status = 200, body = ApiResponse<InstitutionDashboardDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_institution_dashboard(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
) -> Result<ApiResponse<InstitutionDashboardDto>, AppError> {
    assert_permissions(&user, &["dashboards.read"])?;
    Ok(ApiResponse::ok(
        use_cases::get_institution_dashboard(&state).await?,
    ))
}
