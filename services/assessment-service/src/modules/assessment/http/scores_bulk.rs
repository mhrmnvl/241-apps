use axum::Json;
use axum::extract::State;
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::patch::PatchField;
use platform_core::response::ApiResponse;
use serde_json::json;
use uuid::Uuid;

use super::dtos::BulkUpsertStudentScoreRequest;
use crate::modules::assessment::models_scores::StudentScoreBulkResultDto;
use crate::modules::assessment::score_writer::ScoreRow;
use crate::modules::assessment::use_cases::bulk_scores;
use crate::state::AssessmentState;

fn map_records(body: BulkUpsertStudentScoreRequest) -> (uuid::Uuid, Vec<ScoreRow>) {
    let records = body
        .records
        .into_iter()
        .map(|row| ScoreRow {
            enrollment_id: row.enrollment_id,
            score: row.score.map_or(PatchField::Unchanged, PatchField::Set),
            adjusted_score: row.adjusted_score,
            note: row.note,
        })
        .collect();
    (body.assessment_item_id, records)
}

#[utoipa::path(
    post,
    path = "/student-scores/bulk",
    operation_id = "handle_bulk_upsert_student_scores",
    tag = "Student Scores",
    request_body = BulkUpsertStudentScoreRequest,
    responses(
        (status = 201, body = ApiResponse<StudentScoreBulkResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_bulk_upsert(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<BulkUpsertStudentScoreRequest>,
) -> Result<ApiResponse<StudentScoreBulkResultDto>, AppError> {
    assert_permissions(&user, &["student-scores.manage"])?;
    let (item_id, records) = map_records(body);
    let enrollment_ids: Vec<Uuid> = records.iter().map(|row| row.enrollment_id).collect();
    let result = bulk_scores::bulk_upsert(&state, &user, item_id, records).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "student-scores.save",
        Some(item_id.to_string()),
        Some(json!({ "count": enrollment_ids.len(), "enrollmentIds": enrollment_ids })),
    )
    .await;
    Ok(ApiResponse::created(result))
}

#[utoipa::path(
    post,
    path = "/student-scores/assigned/bulk",
    tag = "Student Scores",
    request_body = BulkUpsertStudentScoreRequest,
    responses(
        (status = 201, body = ApiResponse<StudentScoreBulkResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_bulk_upsert_assigned(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<BulkUpsertStudentScoreRequest>,
) -> Result<ApiResponse<StudentScoreBulkResultDto>, AppError> {
    assert_permissions(&user, &["student-scores.manage-assigned"])?;
    let (item_id, records) = map_records(body);
    let enrollment_ids: Vec<Uuid> = records.iter().map(|row| row.enrollment_id).collect();
    let result = bulk_scores::bulk_upsert_assigned(&state, &user, item_id, records).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "student-scores.save",
        Some(item_id.to_string()),
        Some(json!({ "count": enrollment_ids.len(), "enrollmentIds": enrollment_ids })),
    )
    .await;
    Ok(ApiResponse::created(result))
}
