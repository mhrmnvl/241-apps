use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::{PaginationParams, SortOrder};
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::outgoing::domain::{
    ListOutgoingLettersFilter, OutgoingLetter, OutgoingLetterSortBy, OutgoingLetterStatus,
};
use crate::modules::outgoing::use_cases::{get_letter, list_letters};
use crate::state::CorrespondenceState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListOutgoingLettersQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub year: Option<i32>,
    pub category_id: Option<Uuid>,
    pub status: Option<OutgoingLetterStatus>,
    pub search: Option<String>,
    pub sort_by: Option<OutgoingLetterSortBy>,
    pub sort_order: Option<SortOrder>,
}

#[utoipa::path(
    get,
    path = "/correspondence/outgoing-letters",
    tag = "Correspondence Outgoing Letters",
    params(ListOutgoingLettersQuery),
    responses(
        (status = 200, body = PaginatedResponse<OutgoingLetter>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_outgoing_letters(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Query(query): Query<ListOutgoingLettersQuery>,
) -> Result<PaginatedResponse<OutgoingLetter>, AppError> {
    assert_permissions(&user, &["correspondence-letters.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListOutgoingLettersFilter {
        page: page.page,
        limit: page.limit,
        offset: page.offset,
        year: query.year,
        category_id: query.category_id,
        status: query.status,
        search: query.search,
        sort_by: query.sort_by.unwrap_or_default(),
        sort_order: query.sort_order.unwrap_or(SortOrder::Desc),
    };
    let (items, total, page, limit) = list_letters::execute(&state, filter).await?;
    Ok(with_actor_names(&state, PaginatedResponse::new(items, total, page, limit)).await)
}

#[utoipa::path(
    get,
    path = "/correspondence/outgoing-letters/{id}",
    tag = "Correspondence Outgoing Letters",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<OutgoingLetter>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_outgoing_letter(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<OutgoingLetter>, AppError> {
    assert_permissions(&user, &["correspondence-letters.read"])?;
    let letter = get_letter::execute(&state, id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(letter)).await)
}
