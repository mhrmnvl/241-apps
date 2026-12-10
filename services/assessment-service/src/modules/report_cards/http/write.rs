use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::report_cards::dtos::{
    BulkGenerateReportCardDto, PublishClassReportCardDto, ReportCardDto,
    UnpublishClassReportCardDto,
};
use crate::modules::report_cards::dtos_enrollment::{
    BulkClassroomReportCardRequest, GenerateReportCardRequest, UpdateReportCardRequest,
};
use crate::modules::report_cards::use_cases::{generate, mutations, publish, publish_bulk};
use crate::state::AssessmentState;

#[utoipa::path(
    post,
    path = "/student-report-cards/generate",
    tag = "Report Cards",
    request_body = GenerateReportCardRequest,
    responses(
        (status = 201, body = ApiResponse<ReportCardDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_generate(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<GenerateReportCardRequest>,
) -> Result<ApiResponse<ReportCardDto>, AppError> {
    assert_permissions(&user, &["report-cards.create"])?;
    let card = generate::generate_report_card(
        &state,
        body.enrollment_id,
        &body.employee_note,
        body.skip_ranking.unwrap_or(false),
    )
    .await?;
    Ok(ApiResponse::created(card))
}

#[utoipa::path(
    post,
    path = "/student-report-cards/generate/bulk",
    tag = "Report Cards",
    request_body = BulkClassroomReportCardRequest,
    responses(
        (status = 201, body = ApiResponse<BulkGenerateReportCardDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_bulk_generate(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<BulkClassroomReportCardRequest>,
) -> Result<ApiResponse<BulkGenerateReportCardDto>, AppError> {
    assert_permissions(&user, &["report-cards.create"])?;
    let res =
        generate::bulk_generate_report_cards(&state, body.classroom_id, body.semester_id).await?;
    Ok(ApiResponse::created(res))
}

#[utoipa::path(
    patch,
    path = "/student-report-cards/{id}",
    tag = "Report Cards",
    params(("id" = Uuid, Path)),
    request_body = UpdateReportCardRequest,
    responses(
        (status = 200, body = ApiResponse<ReportCardDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateReportCardRequest>,
) -> Result<ApiResponse<ReportCardDto>, AppError> {
    assert_permissions(&user, &["report-cards.update"])?;
    Ok(ApiResponse::ok(
        mutations::update_report_card(&state, id, body).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/student-report-cards/{id}/publish",
    tag = "Report Cards",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ReportCardDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_toggle_publish(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ReportCardDto>, AppError> {
    assert_permissions(&user, &["report-cards.publish"])?;
    Ok(ApiResponse::ok(
        publish::toggle_publish(&state, &user, id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/student-report-cards/publish/bulk",
    tag = "Report Cards",
    request_body = BulkClassroomReportCardRequest,
    responses(
        (status = 201, body = ApiResponse<PublishClassReportCardDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_publish_bulk(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<BulkClassroomReportCardRequest>,
) -> Result<ApiResponse<PublishClassReportCardDto>, AppError> {
    assert_permissions(&user, &["report-cards.publish"])?;
    let res =
        publish_bulk::publish_class(&state, &user, body.classroom_id, body.semester_id).await?;
    Ok(ApiResponse::created(res))
}

#[utoipa::path(
    post,
    path = "/student-report-cards/unpublish/bulk",
    tag = "Report Cards",
    request_body = BulkClassroomReportCardRequest,
    responses(
        (status = 201, body = ApiResponse<UnpublishClassReportCardDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_unpublish_bulk(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<BulkClassroomReportCardRequest>,
) -> Result<ApiResponse<UnpublishClassReportCardDto>, AppError> {
    assert_permissions(&user, &["report-cards.publish"])?;
    let res =
        publish_bulk::unpublish_class(&state, &user, body.classroom_id, body.semester_id).await?;
    Ok(ApiResponse::created(res))
}

#[utoipa::path(
    delete,
    path = "/student-report-cards/{id}",
    tag = "Report Cards",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["report-cards.delete"])?;
    mutations::delete_report_card(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
