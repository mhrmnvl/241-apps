use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use service_kit::access_control::{assert_any_permission, assert_permissions};
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;
use utoipa::OpenApi;
use uuid::Uuid;

use super::domain::{ReportCardFormatQuery, SaveReportCardFormatSettingsRequest};
use super::use_cases;
use crate::shared::report_card_layout::{ArrangedEntry, SubjectPlacementDto};
use crate::shared::report_card_types::{
    PrintedAbsenceDto, PrintedAchievementDto, PrintedCocurricularDto, PrintedExtracurricularDto,
    PrintedPersonalityDto, PrintedStudentDto, PrintedSubjectDto, ReportCardFormatSettingsDto,
    ReportCardPrintDataDto, ReportCardPrintPart, StudentPersonalDataDto, UnscoredSubjectDto,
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
        ReportCardPrintPart,
        PredicateWord,
        PredicateLetter,
        CocurricularLevel,
        PrintSchoolHeader,
        SignerDto,
        SignersDto,
        SaveReportCardFormatSettingsRequest,
        ReportCardFormatSettingsDto,
        PrintedSubjectDto,
        ArrangedEntry<PrintedSubjectDto>,
        UnscoredSubjectDto,
        SubjectPlacementDto,
        PrintedExtracurricularDto,
        PrintedPersonalityDto,
        PrintedAbsenceDto,
        PrintedCocurricularDto,
        PrintedAchievementDto,
        StudentPersonalDataDto,
        PrintedStudentDto,
        ReportCardPrintDataDto,
    ))
)]
pub(crate) struct ReportCardFormatApi;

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
        (status = 200, body = ApiResponse<ReportCardFormatSettingsDto>),
    )
)]
pub(crate) async fn handle_get_settings(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
) -> Result<ApiResponse<ReportCardFormatSettingsDto>, AppError> {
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
    request_body = SaveReportCardFormatSettingsRequest,
    responses(
        (status = 200, body = ApiResponse<ReportCardFormatSettingsDto>),
    )
)]
pub(crate) async fn handle_save_settings(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<SaveReportCardFormatSettingsRequest>,
) -> Result<ApiResponse<ReportCardFormatSettingsDto>, AppError> {
    assert_permissions(&user, &["report-cards.update"])?;
    Ok(ApiResponse::ok(
        use_cases::save_settings(&state, body).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/report-card-formats/classrooms/{classroomId}/data",
    tag = "Report Card Format",
    params(("classroomId" = Uuid, Path), ReportCardFormatQuery),
    responses(
        (status = 200, body = ApiResponse<ReportCardPrintDataDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_classroom_data(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(classroom_id): Path<Uuid>,
    Query(query): Query<ReportCardFormatQuery>,
) -> Result<ApiResponse<ReportCardPrintDataDto>, AppError> {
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
    params(("classroomId" = Uuid, Path), ("enrollmentId" = Uuid, Path), ReportCardFormatQuery),
    responses(
        (status = 200, body = ApiResponse<ReportCardPrintDataDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_enrollment_data(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path((classroom_id, enrollment_id)): Path<(Uuid, Uuid)>,
    Query(query): Query<ReportCardFormatQuery>,
) -> Result<ApiResponse<ReportCardPrintDataDto>, AppError> {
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
