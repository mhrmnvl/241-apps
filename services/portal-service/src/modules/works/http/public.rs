use axum::extract::{Query, State};
use service_kit::error::AppError;

use super::super::domain::{PublicWorkListQuery, WorkDto, WorkKind};
use super::super::use_cases;
use crate::shared::content::published::KindListResponse;
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/public/works",
    tag = "Portal Public Works",
    params(PublicWorkListQuery),
    security(()),
    responses(
        (status = 200, body = KindListResponse<WorkDto, WorkKind>)
    )
)]
pub(crate) async fn handle_list_public_works(
    State(state): State<PortalState>,
    Query(query): Query<PublicWorkListQuery>,
) -> Result<KindListResponse<WorkDto, WorkKind>, AppError> {
    use_cases::list_public_works(&state, query).await
}
