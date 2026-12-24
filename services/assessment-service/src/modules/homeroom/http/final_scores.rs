use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde_json::json;
use uuid::Uuid;

use crate::modules::homeroom::dtos::HomeroomSemesterQuery;
use crate::modules::homeroom::dtos_final::{
    ClassFinalScoresDto, SaveManualScoresRequest, ScoreSubmissionResultDto,
    SubjectFinalScorePrintDto,
};
use crate::modules::homeroom::use_cases::{classrooms, final_scores, mutations};
use crate::platform::academic_lookup::SupervisedClassroom;
use crate::state::AssessmentState;

#[utoipa::path(
    get,
    path = "/final-scores/classrooms",
    operation_id = "handle_list_final_score_classrooms",
    tag = "Final Scores",
    params(HomeroomSemesterQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<SupervisedClassroom>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_classrooms(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<HomeroomSemesterQuery>,
) -> Result<ApiResponse<Vec<SupervisedClassroom>>, AppError> {
    assert_permissions(&user, &["student-scores.read"])?;
    Ok(ApiResponse::ok(
        classrooms::list_final_score_classrooms(&state, &user, query.semester_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/final-scores/classrooms/{classroomId}",
    tag = "Final Scores",
    params(("classroomId" = Uuid, Path), HomeroomSemesterQuery),
    responses(
        (status = 200, body = ApiResponse<ClassFinalScoresDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_for_classroom(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(classroom_id): Path<Uuid>,
    Query(query): Query<HomeroomSemesterQuery>,
) -> Result<ApiResponse<ClassFinalScoresDto>, AppError> {
    assert_permissions(&user, &["student-scores.read"])?;
    Ok(ApiResponse::ok(
        final_scores::get_class_final_scores(&state, &user, classroom_id, query.semester_id)
            .await?,
    ))
}

#[utoipa::path(
    get,
    path = "/final-scores/classrooms/{classroomId}/subjects/{subjectId}",
    tag = "Final Scores",
    params(("classroomId" = Uuid, Path), ("subjectId" = Uuid, Path), HomeroomSemesterQuery),
    responses(
        (status = 200, body = ApiResponse<SubjectFinalScorePrintDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_for_subject(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path((classroom_id, subject_id)): Path<(Uuid, Uuid)>,
    Query(query): Query<HomeroomSemesterQuery>,
) -> Result<ApiResponse<SubjectFinalScorePrintDto>, AppError> {
    assert_permissions(&user, &["student-scores.read"])?;
    Ok(ApiResponse::ok(
        final_scores::get_subject_final_score(
            &state,
            &user,
            classroom_id,
            subject_id,
            query.semester_id,
        )
        .await?,
    ))
}

#[utoipa::path(
    put,
    path = "/final-scores/classrooms/{classroomId}/subjects/{subjectId}/manual",
    tag = "Final Scores",
    params(("classroomId" = Uuid, Path), ("subjectId" = Uuid, Path), HomeroomSemesterQuery),
    request_body = SaveManualScoresRequest,
    responses(
        (status = 204, description = "Saved"),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_save_manual(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path((classroom_id, subject_id)): Path<(Uuid, Uuid)>,
    Query(query): Query<HomeroomSemesterQuery>,
    Json(body): Json<SaveManualScoresRequest>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["student-scores.update"])?;
    let enrollment_ids: Vec<Uuid> = body.scores.iter().map(|row| row.enrollment_id).collect();
    mutations::save_manual_scores(
        &state,
        &user,
        classroom_id,
        subject_id,
        query.semester_id,
        body.scores,
    )
    .await?;
    audit(state.audit_log.as_ref(), Some(user.user_id), "student-scores.save-final", Some(classroom_id.to_string()), Some(json!({ "count": enrollment_ids.len(), "enrollmentIds": enrollment_ids, "subjectId": subject_id, "semesterId": query.semester_id }))).await;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/final-scores/classrooms/{classroomId}/subjects/{subjectId}/submissions",
    tag = "Final Scores",
    params(("classroomId" = Uuid, Path), ("subjectId" = Uuid, Path), HomeroomSemesterQuery),
    responses(
        (status = 201, body = ApiResponse<ScoreSubmissionResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_submit(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path((classroom_id, subject_id)): Path<(Uuid, Uuid)>,
    Query(query): Query<HomeroomSemesterQuery>,
) -> Result<ApiResponse<ScoreSubmissionResultDto>, AppError> {
    assert_permissions(&user, &["student-scores.update"])?;
    let semester_id = query.semester_id;
    let result =
        mutations::submit_scores(&state, &user, classroom_id, subject_id, semester_id).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "student-scores.submit",
        Some(classroom_id.to_string()),
        Some(json!({ "subjectId": subject_id, "semesterId": semester_id })),
    )
    .await;
    Ok(ApiResponse::created(result))
}
