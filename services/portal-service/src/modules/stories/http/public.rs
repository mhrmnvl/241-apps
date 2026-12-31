use axum::extract::{Query, State};
use service_kit::error::AppError;

use super::super::domain::{PublicStoryListQuery, StoryDto, StoryKind};
use super::super::use_cases;
use crate::shared::content::published::KindListResponse;
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/public/stories",
    tag = "Portal Public Stories",
    params(PublicStoryListQuery),
    security(()),
    responses(
        (status = 200, body = KindListResponse<StoryDto, StoryKind>)
    )
)]
pub(crate) async fn handle_list_public_stories(
    State(state): State<PortalState>,
    Query(query): Query<PublicStoryListQuery>,
) -> Result<KindListResponse<StoryDto, StoryKind>, AppError> {
    use_cases::list_public_stories(&state, query).await
}
