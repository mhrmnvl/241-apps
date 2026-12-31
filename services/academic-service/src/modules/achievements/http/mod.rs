mod dto;
mod handlers;
mod internal;

use axum::Router;
use axum::routing::{get, patch, post};
use utoipa::OpenApi;

use crate::modules::achievements::domain::{
    AchievementDto, AchievementsByEnrollmentsInput, SaveAchievementInput,
};
use crate::state::AcademicState;
use dto::SetAchievementsPublicRequest;

#[derive(OpenApi)]
#[openapi(
    paths(
        internal::handle_by_enrollments,
        handlers::handle_list_achievements,
        handlers::handle_create_achievement,
        handlers::handle_update_achievement,
        handlers::handle_set_achievements_public,
        handlers::handle_delete_achievement,
    ),
    components(schemas(
        SaveAchievementInput,
        AchievementsByEnrollmentsInput,
        AchievementDto,
        SetAchievementsPublicRequest,
    ))
)]
pub(crate) struct AchievementsApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/achievements/by-enrollments",
            post(internal::handle_by_enrollments),
        )
        .route(
            "/achievements",
            get(handlers::handle_list_achievements).post(handlers::handle_create_achievement),
        )
        .route(
            "/achievements/bulk",
            patch(handlers::handle_set_achievements_public),
        )
        .route(
            "/achievements/{id}",
            patch(handlers::handle_update_achievement).delete(handlers::handle_delete_achievement),
        )
}
