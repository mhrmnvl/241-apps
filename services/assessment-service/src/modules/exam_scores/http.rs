use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde::Deserialize;
use service_clients::assessment::ReceiveExamScoreRequest;
use utoipa::{IntoParams, OpenApi};
use uuid::Uuid;

use super::domain::{ExamScoreDto, ExamScoreReceiptDto};
use super::groups::{self, ExamScoreGroupDto};
use super::use_cases::{self, ListExamScoresFilter};
use crate::state::AssessmentState;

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
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_receive_exam_score(
    _token: ProvisioningToken,
    State(state): State<AssessmentState>,
    Json(body): Json<ReceiveExamScoreRequest>,
) -> Result<ApiResponse<ExamScoreReceiptDto>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::upsert_exam_score(&state, &body).await?,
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
