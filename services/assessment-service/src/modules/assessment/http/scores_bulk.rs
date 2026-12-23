use axum::Json;
use axum::extract::State;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::patch::PatchField;
use platform_core::response::ApiResponse;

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
    Ok(ApiResponse::created(
        bulk_scores::bulk_upsert(&state, &user, item_id, records).await?,
    ))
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
    Ok(ApiResponse::created(
        bulk_scores::bulk_upsert_assigned(&state, &user, item_id, records).await?,
    ))
}
