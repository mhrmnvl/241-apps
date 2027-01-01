use super::{
    domain::{
        AcademicYearSetupDto, AcademicYearSetupQuery, CopyAcademicYearSetupRequest,
        SetupCopyResultDto, SetupEnrollmentsDto, SetupPart, SetupProgressDto, SetupRefusalDto,
        Years,
    },
    use_cases,
};
use crate::state::AcademicState;
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::{get, post},
};
use service_kit::{
    access_control::assert_permissions, audit_log::audit, auth::AuthenticatedUser,
    change_log::mark_change_recorded, error::AppError, response::ApiResponse,
};
use utoipa::OpenApi;
use uuid::Uuid;

#[derive(OpenApi)]
#[openapi(
    paths(handle_academic_year_setup, handle_copy_academic_year_setup),
    components(schemas(
        AcademicYearSetupDto,
        CopyAcademicYearSetupRequest,
        SetupPart,
        SetupCopyResultDto,
        SetupProgressDto,
        SetupEnrollmentsDto,
        SetupRefusalDto
    ))
)]
pub(crate) struct AcademicYearSetupsApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/academic-years/{id}/setup",
            get(handle_academic_year_setup),
        )
        .route(
            "/academic-years/{id}/setup/copies",
            post(handle_copy_academic_year_setup),
        )
}

#[utoipa::path(
    get,
    path = "/academic-years/{id}/setup",
    tag = "Academic Years",
    params(("id" = Uuid, Path), AcademicYearSetupQuery),
    responses((status = 200, body = ApiResponse<AcademicYearSetupDto>))
)]
async fn handle_academic_year_setup(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Query(query): Query<AcademicYearSetupQuery>,
) -> Result<ApiResponse<AcademicYearSetupDto>, AppError> {
    assert_permissions(&user, &["academic-years.update"])?;
    let years = Years {
        source: query.source_academic_year_id,
        target: id,
    };
    Ok(ApiResponse::ok(use_cases::status(&state, years).await?))
}

#[utoipa::path(
    post,
    path = "/academic-years/{id}/setup/copies",
    tag = "Academic Years",
    params(("id" = Uuid, Path)),
    request_body = CopyAcademicYearSetupRequest,
    responses(
        (status = 200, body = ApiResponse<SetupCopyResultDto>),
        (status = 404),
        (status = 503)
    )
)]
async fn handle_copy_academic_year_setup(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<CopyAcademicYearSetupRequest>,
) -> Result<ApiResponse<SetupCopyResultDto>, AppError> {
    let permissions: &[&str] = match input.part {
        SetupPart::Curricula => &[
            "curricula.create",
            "curriculum-subjects.create",
            "curricula.update",
        ],
        SetupPart::HomeroomTeachers => &["classrooms.create"],
        SetupPart::TeachingAssignments => &["teaching-assignments.create"],
        SetupPart::Schedules => &["schedules.update"],
    };
    assert_permissions(&user, permissions)?;
    let years = Years {
        source: input.source_academic_year_id,
        target: id,
    };
    let result = use_cases::copy(&state, years, &input).await?;
    if input.is_preview {
        mark_change_recorded();
    } else {
        let metadata = serde_json::json!({
            "part": input.part,
            "sourceAcademicYearId": years.source,
            "created": result.created,
            "skipped": result.skipped,
            "refused": result.refused.len()
        });
        audit(
            state.audit_log.as_ref(),
            Some(user.user_id),
            "academic-years.copy",
            Some(id.to_string()),
            Some(metadata),
        )
        .await;
    }
    Ok(ApiResponse::ok(result))
}
