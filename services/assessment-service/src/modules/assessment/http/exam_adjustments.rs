use axum::Json;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde_json::json;
use uuid::Uuid;

use super::dtos::{ExamScoreAdjustmentScopeQuery, SaveExamScoreAdjustmentsRequest};
use crate::modules::assessment::domain_exam::validate_adjustment_scope;
use crate::modules::assessment::models_scores::ExamScoreAdjustmentsDto;
use crate::modules::assessment::use_cases::exam_adjustments;
use crate::state::AssessmentState;

#[utoipa::path(
    get,
    path = "/exam-scores/adjustments",
    tag = "Exam Scores",
    params(ExamScoreAdjustmentScopeQuery),
    responses(
        (status = 200, body = ApiResponse<ExamScoreAdjustmentsDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_adjustments(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<ExamScoreAdjustmentScopeQuery>,
) -> Result<ApiResponse<ExamScoreAdjustmentsDto>, AppError> {
    assert_permissions(&user, &["exam-scores.read"])?;
    let scope = validate_adjustment_scope(
        query.classroom_id,
        query.subject_id,
        query.semester_id,
        &query.exam_title,
        query.event_name.as_deref(),
        query.exam_type.as_deref(),
    )?;
    Ok(ApiResponse::ok(
        exam_adjustments::list_adjustments(&state, &user, scope).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/exam-scores/adjustments",
    tag = "Exam Scores",
    request_body = SaveExamScoreAdjustmentsRequest,
    responses(
        (status = 204, description = "Saved"),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_save_adjustments(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<SaveExamScoreAdjustmentsRequest>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["student-scores.update"])?;
    let scope = validate_adjustment_scope(
        body.classroom_id,
        body.subject_id,
        body.semester_id,
        &body.exam_title,
        body.event_name.as_deref(),
        body.exam_type.as_deref(),
    )?;
    let entries: Vec<(Uuid, Option<f64>)> = body
        .scores
        .into_iter()
        .map(|row| (row.student_id, row.adjusted_score))
        .collect();
    exam_adjustments::save_adjustments(&state, &user, scope, &entries).await?;
    let student_ids: Vec<Uuid> = entries.iter().map(|(student_id, _)| *student_id).collect();
    audit(state.audit_log.as_ref(), Some(user.user_id), "exam-scores.adjust", None, Some(json!({ "count": student_ids.len(), "studentIds": student_ids, "classroomId": body.classroom_id, "subjectId": body.subject_id, "semesterId": body.semester_id }))).await;
    Ok(StatusCode::NO_CONTENT)
}
