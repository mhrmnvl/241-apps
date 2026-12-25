use axum::Json;
use axum::extract::{Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde_json::json;
use uuid::Uuid;

use crate::modules::graduations::domain::{
    BulkGraduateInput, BulkGraduationResultDto, GraduationCandidateListDto, GraduationHoldDto,
};
use crate::modules::graduations::http::dto::ListGraduationHoldsQuery;
use crate::modules::graduations::use_cases::{bulk_graduate, candidates, holds};
use crate::state::StudentState;

#[utoipa::path(
    get,
    path = "/student-graduations/candidates",
    tag = "Graduations",
    responses(
        (status = 200, body = ApiResponse<GraduationCandidateListDto>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_candidates(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
) -> Result<ApiResponse<GraduationCandidateListDto>, AppError> {
    assert_permissions(&user, &["graduations.read"])?;
    Ok(ApiResponse::ok(candidates::execute(&state).await?))
}

#[utoipa::path(
    get,
    path = "/student-graduations/holds",
    tag = "Graduations",
    params(ListGraduationHoldsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<GraduationHoldDto>>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_holds(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Query(query): Query<ListGraduationHoldsQuery>,
) -> Result<ApiResponse<Vec<GraduationHoldDto>>, AppError> {
    assert_permissions(&user, &["graduations.read"])?;
    Ok(ApiResponse::ok(
        holds::execute(&state, query.academic_year_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/student-graduations/bulk",
    tag = "Graduations",
    request_body = BulkGraduateInput,
    responses(
        (status = 201, body = ApiResponse<BulkGraduationResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_bulk_graduate(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Json(input): Json<BulkGraduateInput>,
) -> Result<ApiResponse<BulkGraduationResultDto>, AppError> {
    assert_permissions(&user, &["graduations.create"])?;
    let student_ids: Vec<Uuid> = input.students.iter().map(|row| row.student_id).collect();
    let result = bulk_graduate::execute(&state, input).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "graduations.create",
        None,
        Some(json!({ "count": result.graduated, "held": result.held, "studentIds": student_ids })),
    )
    .await;
    Ok(ApiResponse::created(result))
}
