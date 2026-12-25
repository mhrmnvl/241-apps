use axum::Json;
use axum::extract::State;
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde_json::json;
use uuid::Uuid;

use crate::modules::promotions::domain::{
    GenerateRecommendationInput, PromotionInput, PromotionPreviewDto, PromotionRecommendationDto,
    PromotionResultDto,
};
use crate::modules::promotions::use_cases::{preview, promote, recommend};
use crate::state::StudentState;

#[utoipa::path(
    post,
    path = "/student-promotions/recommend",
    tag = "Semesters",
    request_body = GenerateRecommendationInput,
    responses(
        (status = 200, body = ApiResponse<PromotionRecommendationDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_recommend_promotions(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Json(input): Json<GenerateRecommendationInput>,
) -> Result<ApiResponse<PromotionRecommendationDto>, AppError> {
    assert_permissions(&user, &["semesters.create"])?;
    Ok(ApiResponse::ok(recommend::execute(&state, &input).await?))
}

#[utoipa::path(
    post,
    path = "/student-promotions/preview",
    tag = "Semesters",
    request_body = PromotionInput,
    responses(
        (status = 200, body = ApiResponse<PromotionPreviewDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_preview_promotions(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Json(input): Json<PromotionInput>,
) -> Result<ApiResponse<PromotionPreviewDto>, AppError> {
    assert_permissions(&user, &["semesters.create"])?;
    Ok(ApiResponse::ok(preview::execute(&state, &input).await?))
}

#[utoipa::path(
    post,
    path = "/student-promotions",
    tag = "Semesters",
    request_body = PromotionInput,
    responses(
        (status = 200, body = ApiResponse<PromotionResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_execute_promotions(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Json(input): Json<PromotionInput>,
) -> Result<ApiResponse<PromotionResultDto>, AppError> {
    assert_permissions(&user, &["semesters.create"])?;
    let result = promote::execute(&state, &input).await?;
    let student_ids: Vec<Uuid> = input.students.iter().map(|row| row.student_id).collect();
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "enrollments.promote",
        None,
        Some(json!({ "count": result.promoted + result.repeated, "studentIds": student_ids })),
    )
    .await;
    Ok(ApiResponse::ok(result))
}
