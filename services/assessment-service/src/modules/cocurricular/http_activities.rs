use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde_json::json;
use uuid::Uuid;

use super::dtos::{
    CocurricularDetailDto, CocurricularSemesterQuery, CreateCocurricularActivityRequest,
    SaveCocurricularScoresRequest, UpdateCocurricularActivityRequest,
};
use super::use_cases_activities;
use crate::state::AssessmentState;

#[utoipa::path(
    post,
    path = "/cocurricular-scores/classrooms/{classroomId}/activities",
    tag = "Cocurricular",
    params(("classroomId" = Uuid, Path), CocurricularSemesterQuery),
    request_body = CreateCocurricularActivityRequest,
    responses(
        (status = 201, body = ApiResponse<CocurricularDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_activity(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(classroom_id): Path<Uuid>,
    Query(query): Query<CocurricularSemesterQuery>,
    Json(body): Json<CreateCocurricularActivityRequest>,
) -> Result<ApiResponse<CocurricularDetailDto>, AppError> {
    assert_permissions(&user, &["cocurricular-scores.manage"])?;
    Ok(ApiResponse::created(
        use_cases_activities::create_activity(&state, &user, classroom_id, query.semester_id, body)
            .await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/cocurricular-scores/activities/{id}",
    tag = "Cocurricular",
    params(("id" = Uuid, Path)),
    request_body = UpdateCocurricularActivityRequest,
    responses(
        (status = 200, body = ApiResponse<CocurricularDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_activity(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateCocurricularActivityRequest>,
) -> Result<ApiResponse<CocurricularDetailDto>, AppError> {
    assert_permissions(&user, &["cocurricular-scores.manage"])?;
    Ok(ApiResponse::ok(
        use_cases_activities::update_activity(&state, &user, id, body).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/cocurricular-scores/activities/{id}",
    tag = "Cocurricular",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<CocurricularDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_activity(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<CocurricularDetailDto>, AppError> {
    assert_permissions(&user, &["cocurricular-scores.manage"])?;
    Ok(ApiResponse::ok(
        use_cases_activities::delete_activity(&state, &user, id).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/cocurricular-scores/activities/{id}/scores",
    operation_id = "handle_save_cocurricular_scores",
    tag = "Cocurricular",
    params(("id" = Uuid, Path)),
    request_body = SaveCocurricularScoresRequest,
    responses(
        (status = 200, body = ApiResponse<CocurricularDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_save_scores(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
    Json(body): Json<SaveCocurricularScoresRequest>,
) -> Result<ApiResponse<CocurricularDetailDto>, AppError> {
    assert_permissions(&user, &["cocurricular-scores.manage"])?;
    let enrollment_ids: Vec<Uuid> = body.scores.iter().map(|row| row.enrollment_id).collect();
    let detail = use_cases_activities::save_scores(&state, &user, id, body.scores).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "cocurricular-scores.save",
        Some(id.to_string()),
        Some(json!({ "count": enrollment_ids.len(), "enrollmentIds": enrollment_ids })),
    )
    .await;
    Ok(ApiResponse::ok(detail))
}

#[utoipa::path(
    post,
    path = "/cocurricular-scores/activities/{id}/submit",
    tag = "Cocurricular",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<CocurricularDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_submit_activity(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<CocurricularDetailDto>, AppError> {
    assert_permissions(&user, &["cocurricular-scores.manage"])?;
    let detail = use_cases_activities::submit_activity(&state, &user, id).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "cocurricular-scores.submit",
        Some(id.to_string()),
        None,
    )
    .await;
    Ok(ApiResponse::ok(detail))
}

#[utoipa::path(
    post,
    path = "/cocurricular-scores/classrooms/{classroomId}/submit",
    tag = "Cocurricular",
    params(("classroomId" = Uuid, Path), CocurricularSemesterQuery),
    responses(
        (status = 200, body = ApiResponse<CocurricularDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_submit_classroom(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(classroom_id): Path<Uuid>,
    Query(query): Query<CocurricularSemesterQuery>,
) -> Result<ApiResponse<CocurricularDetailDto>, AppError> {
    assert_permissions(&user, &["cocurricular-scores.manage"])?;
    let semester_id = query.semester_id;
    let detail =
        use_cases_activities::submit_classroom(&state, &user, classroom_id, semester_id).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "cocurricular-scores.submit",
        Some(classroom_id.to_string()),
        Some(json!({ "semesterId": semester_id })),
    )
    .await;
    Ok(ApiResponse::ok(detail))
}
