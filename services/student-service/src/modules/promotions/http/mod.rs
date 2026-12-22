pub(crate) mod handlers;

use axum::Router;
use axum::routing::post;
use utoipa::OpenApi;

use crate::modules::promotions::domain::{
    GenerateRecommendationInput, PromotionAction, PromotionFullClassDto, PromotionInput,
    PromotionPreviewDto, PromotionPreviewItemDto, PromotionRecommendationDto,
    PromotionRecommendationItemDto, PromotionResultDto, PromotionStudentInput,
};
use crate::state::StudentState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::handle_recommend_promotions,
        handlers::handle_preview_promotions,
        handlers::handle_execute_promotions,
    ),
    components(schemas(
        PromotionAction,
        GenerateRecommendationInput,
        PromotionStudentInput,
        PromotionInput,
        PromotionRecommendationItemDto,
        PromotionRecommendationDto,
        PromotionPreviewItemDto,
        PromotionFullClassDto,
        PromotionPreviewDto,
        PromotionResultDto,
    ))
)]
pub struct PromotionsApi;

pub(crate) fn router() -> Router<StudentState> {
    Router::new()
        .route(
            "/student-promotions/recommend",
            post(handlers::handle_recommend_promotions),
        )
        .route(
            "/student-promotions/preview",
            post(handlers::handle_preview_promotions),
        )
}

pub(crate) fn bulk_router() -> Router<StudentState> {
    Router::new().route(
        "/student-promotions",
        post(handlers::handle_execute_promotions),
    )
}
