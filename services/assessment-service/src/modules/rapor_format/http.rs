use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use utoipa::OpenApi;
use uuid::Uuid;

use super::domain::{RaporFormatQuery, SaveRaporFormatSettingsRequest};
use super::use_cases;
use crate::shared::rapor_layout::ArrangedEntry;
use crate::shared::rapor_types::{
    PrintedAbsenceDto, PrintedAchievementDto, PrintedCocurricularDto, PrintedExtracurricularDto,
    PrintedPersonalityDto, PrintedStudentDto, PrintedSubjectDto, RaporFormatSettingsDto,
    RaporPrintDataDto, RaporPrintPart, StudentBiodataDto, UnscoredSubjectDto,
};
use crate::shared::types::{
    CocurricularLevel, PredicateLetter, PredicateWord, PrintSchoolHeader, SignerDto, SignersDto,
};
use crate::state::AssessmentState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handle_get_settings,
        handle_save_settings,
        handle_classroom_data,
        handle_enrollment_data,
    ),
    components(schemas(
        RaporPrintPart,
        PredicateWord,
        PredicateLetter,
        CocurricularLevel,
        PrintSchoolHeader,
        SignerDto,
        SignersDto,
        SaveRaporFormatSettingsRequest,
        RaporFormatSettingsDto,
        PrintedSubjectDto,
        ArrangedEntry<PrintedSubjectDto>,
        UnscoredSubjectDto,
        PrintedExtracurricularDto,
        PrintedPersonalityDto,
        PrintedAbsenceDto,
        PrintedCocurricularDto,
        PrintedAchievementDto,
        StudentBiodataDto,
        PrintedStudentDto,
        RaporPrintDataDto,
    ))
)]
pub(crate) struct RaporFormatApi;

pub(crate) fn router() -> Router<AssessmentState> {
    Router::new().route(
        "/report-card-formats/settings",
        get(handle_get_settings).put(handle_save_settings),
    )
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    Router::new()
        .route(
            "/report-card-formats/classrooms/{classroomId}/data",
            get(handle_classroom_data),
        )
        .route(
            "/report-card-formats/classrooms/{classroomId}/enrollments/{enrollmentId}/data",
            get(handle_enrollment_data),
        )
}

#[utoipa::path(
    get,
    path = "/report-card-formats/settings",
    tag = "Report Card Format",
    responses(
        (status = 200, body = ApiResponse<RaporFormatSettingsDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_settings(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
) -> Result<ApiResponse<RaporFormatSettingsDto>, AppError> {
    assert_any_permission(
        &user,
        &[
            "report-cards.read",
            "homeroom-records.read",
            "extracurricular-scores.read",
        ],
    )?;
    Ok(ApiResponse::ok(use_cases::get_settings(&state).await?))
}

#[utoipa::path(
    put,
    path = "/report-card-formats/settings",
    tag = "Report Card Format",
    request_body = SaveRaporFormatSettingsRequest,
    responses(
        (status = 200, body = ApiResponse<RaporFormatSettingsDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_save_settings(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<SaveRaporFormatSettingsRequest>,
) -> Result<ApiResponse<RaporFormatSettingsDto>, AppError> {
    assert_permissions(&user, &["report-cards.update"])?;
    Ok(ApiResponse::ok(
        use_cases::save_settings(&state, body).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/report-card-formats/classrooms/{classroomId}/data",
    tag = "Report Card Format",
    params(("classroomId" = Uuid, Path), RaporFormatQuery),
    responses(
        (status = 200, body = ApiResponse<RaporPrintDataDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_classroom_data(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(classroom_id): Path<Uuid>,
    Query(query): Query<RaporFormatQuery>,
) -> Result<ApiResponse<RaporPrintDataDto>, AppError> {
    assert_permissions(&user, &["homeroom-records.read"])?;
    let part = query.part.unwrap_or_default();
    Ok(ApiResponse::ok(
        use_cases::get_print_data(&state, &user, classroom_id, None, query.semester_id, part)
            .await?,
    ))
}

#[utoipa::path(
    get,
    path = "/report-card-formats/classrooms/{classroomId}/enrollments/{enrollmentId}/data",
    tag = "Report Card Format",
    params(("classroomId" = Uuid, Path), ("enrollmentId" = Uuid, Path), RaporFormatQuery),
    responses(
        (status = 200, body = ApiResponse<RaporPrintDataDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_enrollment_data(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path((classroom_id, enrollment_id)): Path<(Uuid, Uuid)>,
    Query(query): Query<RaporFormatQuery>,
) -> Result<ApiResponse<RaporPrintDataDto>, AppError> {
    assert_permissions(&user, &["homeroom-records.read"])?;
    let part = query.part.unwrap_or_default();
    Ok(ApiResponse::ok(
        use_cases::get_print_data(
            &state,
            &user,
            classroom_id,
            Some(enrollment_id),
            query.semester_id,
            part,
        )
        .await?,
    ))
}
