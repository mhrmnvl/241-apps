use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use jiff::Timestamp;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde::Deserialize;
use utoipa::{IntoParams, OpenApi, ToSchema};
use uuid::Uuid;

use super::domain::{ExamScoreDto, ExamScoreReceiptDto, ReceiveExamScoreInput};
use super::groups::{self, ExamScoreGroupDto};
use super::use_cases::{self, ListExamScoresFilter};
use crate::state::AssessmentState;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReceiveExamScoreRequest {
    pub exam_session_id: Uuid,
    pub enrollment_id: Uuid,
    pub student_id: Uuid,
    #[serde(default)]
    pub student_name: Option<String>,
    #[serde(default)]
    pub student_nis: Option<String>,
    pub subject_id: Uuid,
    pub grade_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub exam_title: String,
    #[serde(default)]
    pub event_id: Option<Uuid>,
    #[serde(default)]
    pub event_name: Option<String>,
    #[serde(default)]
    pub exam_type: Option<String>,
    pub raw_score: f64,
    pub max_score: f64,
    pub score: f64,
    pub graded_at: Timestamp,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExamScoreQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub semester_id: Option<Uuid>,
    pub grade_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub subject_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExamScoreGroupQuery {
    pub semester_id: Option<Uuid>,
}

#[derive(OpenApi)]
#[openapi(
    paths(
        handle_receive_exam_score,
        handle_list_exam_scores,
        handle_list_exam_score_groups
    ),
    components(schemas(
        ReceiveExamScoreRequest,
        ExamScoreReceiptDto,
        ExamScoreDto,
        ExamScoreGroupDto
    ))
)]
pub(crate) struct ExamScoresApi;

pub(crate) fn router() -> Router<AssessmentState> {
    Router::new()
        .route(
            "/exam-scores",
            get(handle_list_exam_scores).post(handle_receive_exam_score),
        )
        .route("/exam-scores/groups", get(handle_list_exam_score_groups))
}

#[utoipa::path(
    post,
    path = "/exam-scores",
    tag = "Exam Scores",
    request_body = ReceiveExamScoreRequest,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<ExamScoreReceiptDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_receive_exam_score(
    _token: ProvisioningToken,
    State(state): State<AssessmentState>,
    Json(body): Json<ReceiveExamScoreRequest>,
) -> Result<ApiResponse<ExamScoreReceiptDto>, AppError> {
    let input = ReceiveExamScoreInput {
        exam_session_id: body.exam_session_id,
        enrollment_id: body.enrollment_id,
        student_id: body.student_id,
        student_name: body.student_name,
        student_nis: body.student_nis,
        subject_id: body.subject_id,
        grade_id: body.grade_id,
        classroom_id: body.classroom_id,
        semester_id: body.semester_id,
        exam_title: body.exam_title,
        event_id: body.event_id,
        event_name: body.event_name,
        exam_type: body.exam_type,
        raw_score: body.raw_score,
        max_score: body.max_score,
        score: body.score,
        graded_at: body.graded_at,
    };
    Ok(ApiResponse::ok(
        use_cases::upsert_exam_score(&state, input).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/exam-scores",
    tag = "Exam Scores",
    params(ExamScoreQuery),
    responses(
        (status = 200, body = PaginatedResponse<ExamScoreDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_exam_scores(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<ExamScoreQuery>,
) -> Result<PaginatedResponse<ExamScoreDto>, AppError> {
    assert_permissions(&user, &["exam-scores.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListExamScoresFilter {
        semester: query.semester_id,
        grade: query.grade_id,
        classroom: query.classroom_id,
        subject: query.subject_id,
    };
    let (data, total) = use_cases::list_exam_scores(&state, &user, filter, page).await?;
    Ok(PaginatedResponse::new(data, total, page.page, page.limit))
}

#[utoipa::path(
    get,
    path = "/exam-scores/groups",
    tag = "Exam Scores",
    params(ExamScoreGroupQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<ExamScoreGroupDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_exam_score_groups(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<ExamScoreGroupQuery>,
) -> Result<ApiResponse<Vec<ExamScoreGroupDto>>, AppError> {
    assert_permissions(&user, &["exam-scores.read"])?;
    Ok(ApiResponse::ok(
        groups::list_exam_score_groups(&state, &user, query.semester_id).await?,
    ))
}
