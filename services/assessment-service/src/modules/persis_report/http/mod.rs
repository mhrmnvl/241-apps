mod classroom;

use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use utoipa::OpenApi;

use super::dtos::{
    PersisBandDescriptionsDto, PersisClassStatusDto, PersisPackageInfoDto, PersisPackageUploadForm,
    PersisProgramStatusDto, PersisReportSettingDto, PersisSubjectMappingDto, PersisSubjectState,
    PersisSubjectStatusDto,
};
use super::use_cases;
use crate::state::AssessmentState;

const PERMISSION: &[&str] = &["persis-reports.manage"];

#[derive(OpenApi)]
#[openapi(
    paths(
        handle_get_persis_setting,
        handle_replace_persis_setting,
        classroom::handle_persis_roster,
        classroom::handle_persis_upload,
        classroom::handle_persis_status,
        classroom::handle_persis_filled,
    ),
    components(schemas(
        PersisReportSettingDto,
        PersisSubjectMappingDto,
        PersisBandDescriptionsDto,
        PersisPackageUploadForm,
        PersisClassStatusDto,
        PersisPackageInfoDto,
        PersisSubjectStatusDto,
        PersisSubjectState,
        PersisProgramStatusDto,
    ))
)]
pub(crate) struct PersisReportApi;

pub(super) fn router() -> Router<AssessmentState> {
    Router::new().route(
        "/persis-reports/setting",
        get(handle_get_persis_setting).put(handle_replace_persis_setting),
    )
}

pub(super) fn bulk_router() -> Router<AssessmentState> {
    Router::new()
        .route(
            "/persis-reports/classrooms/{classroomId}/roster",
            get(classroom::handle_persis_roster),
        )
        .route(
            "/persis-reports/classrooms/{classroomId}/status",
            get(classroom::handle_persis_status),
        )
        .route(
            "/persis-reports/classrooms/{classroomId}/filled",
            get(classroom::handle_persis_filled),
        )
}

pub(super) fn package_router() -> Router<AssessmentState> {
    Router::new().route(
        "/persis-reports/classrooms/{classroomId}/package",
        post(classroom::handle_persis_upload),
    )
}

#[utoipa::path(
    get,
    path = "/persis-reports/setting",
    tag = "PERSIS Report",
    responses(
        (status = 200, body = ApiResponse<PersisReportSettingDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
async fn handle_get_persis_setting(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
) -> Result<ApiResponse<PersisReportSettingDto>, AppError> {
    assert_permissions(&user, PERMISSION)?;
    Ok(ApiResponse::ok(use_cases::get_setting(&state).await?))
}

#[utoipa::path(
    put,
    path = "/persis-reports/setting",
    tag = "PERSIS Report",
    request_body = PersisReportSettingDto,
    responses(
        (status = 200, body = ApiResponse<PersisReportSettingDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
async fn handle_replace_persis_setting(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<PersisReportSettingDto>,
) -> Result<ApiResponse<PersisReportSettingDto>, AppError> {
    assert_permissions(&user, PERMISSION)?;
    Ok(ApiResponse::ok(
        use_cases::replace_setting(&state, body).await?,
    ))
}
