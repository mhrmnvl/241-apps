use axum::extract::{Path, Query, State};
use axum::routing::{get, put};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde::Deserialize;
use serde_json::json;
use utoipa::{IntoParams, OpenApi};
use uuid::Uuid;

use super::domain::{
    ExtracurricularScoreDto, ExtracurricularScoreInput, ExtracurricularScoreSummaryDto,
    SaveExtracurricularScoresRequest,
};
use super::use_cases;
use crate::shared::types::PredicateLetter;
use crate::state::AssessmentState;

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExtracurricularSemesterQuery {
    pub semester_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExtracurricularListQuery {
    pub semester_id: Option<Uuid>,
    pub mine_only: Option<bool>,
}

#[derive(OpenApi)]
#[openapi(
    paths(handle_list, handle_get_scores, handle_save_scores),
    components(schemas(
        PredicateLetter,
        ExtracurricularScoreSummaryDto,
        ExtracurricularScoreDto,
        ExtracurricularScoreInput,
        SaveExtracurricularScoresRequest,
    ))
)]
pub(crate) struct ExtracurricularApi;

pub(crate) fn router() -> Router<AssessmentState> {
    Router::new()
        .route("/extracurricular-scores", get(handle_list))
        .route("/extracurricular-scores/{id}", get(handle_get_scores))
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    Router::new().route("/extracurricular-scores/{id}", put(handle_save_scores))
}

#[utoipa::path(
    get,
    path = "/extracurricular-scores",
    operation_id = "handle_list_extracurricular_scores",
    tag = "Extracurricular Scores",
    params(ExtracurricularListQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<ExtracurricularScoreSummaryDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<ExtracurricularListQuery>,
) -> Result<ApiResponse<Vec<ExtracurricularScoreSummaryDto>>, AppError> {
    assert_permissions(&user, &["extracurricular-scores.read"])?;
    Ok(ApiResponse::ok(
        use_cases::list_summaries(
            &state,
            &user,
            query.semester_id,
            query.mine_only.unwrap_or(false),
        )
        .await?,
    ))
}

#[utoipa::path(
    get,
    path = "/extracurricular-scores/{id}",
    tag = "Extracurricular Scores",
    params(("id" = Uuid, Path), ExtracurricularSemesterQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<ExtracurricularScoreDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_scores(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
    Query(query): Query<ExtracurricularSemesterQuery>,
) -> Result<ApiResponse<Vec<ExtracurricularScoreDto>>, AppError> {
    assert_permissions(&user, &["extracurricular-scores.read"])?;
    Ok(ApiResponse::ok(
        use_cases::get_scores(&state, id, query.semester_id).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/extracurricular-scores/{id}",
    operation_id = "handle_save_extracurricular_scores",
    tag = "Extracurricular Scores",
    params(("id" = Uuid, Path), ExtracurricularSemesterQuery),
    request_body = SaveExtracurricularScoresRequest,
    responses(
        (status = 200, body = ApiResponse<Vec<ExtracurricularScoreDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_save_scores(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
    Query(query): Query<ExtracurricularSemesterQuery>,
    Json(body): Json<SaveExtracurricularScoresRequest>,
) -> Result<ApiResponse<Vec<ExtracurricularScoreDto>>, AppError> {
    assert_permissions(&user, &["extracurricular-scores.manage"])?;
    let enrollment_ids: Vec<Uuid> = body.scores.iter().map(|row| row.enrollment_id).collect();
    let scores = use_cases::save_scores(&state, &user, id, query.semester_id, body.scores).await?;
    audit(state.audit_log.as_ref(), Some(user.user_id), "extracurricular-scores.save", Some(id.to_string()), Some(json!({ "count": enrollment_ids.len(), "enrollmentIds": enrollment_ids, "semesterId": query.semester_id }))).await;
    Ok(ApiResponse::ok(scores))
}
