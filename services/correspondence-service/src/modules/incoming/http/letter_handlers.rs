use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::{PaginationParams, SortOrder};
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::incoming::domain::{
    CreateIncomingLetterInput, IncomingDispositionStatus, IncomingLetter, IncomingLetterSortBy,
    IncomingLetterUrgency, ListIncomingLettersFilter, UpdateIncomingLetterInput,
};
use crate::modules::incoming::use_cases::{
    create_incoming, delete_incoming, get_incoming, list_incoming, update_incoming,
};
use crate::state::CorrespondenceState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListIncomingLettersQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub year: Option<i32>,
    pub urgency: Option<IncomingLetterUrgency>,
    pub disposition_status: Option<IncomingDispositionStatus>,
    pub search: Option<String>,
    pub sort_by: Option<IncomingLetterSortBy>,
    pub sort_order: Option<SortOrder>,
}

#[utoipa::path(
    get,
    path = "/correspondence/incoming-letters",
    tag = "Correspondence Incoming Letters",
    params(ListIncomingLettersQuery),
    responses(
        (status = 200, body = PaginatedResponse<IncomingLetter>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_incoming_letters(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Query(query): Query<ListIncomingLettersQuery>,
) -> Result<PaginatedResponse<IncomingLetter>, AppError> {
    assert_permissions(&user, &["correspondence-incoming.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListIncomingLettersFilter {
        page: page.page,
        limit: page.limit,
        offset: page.offset,
        year: query.year,
        urgency: query.urgency,
        disposition_status: query.disposition_status,
        search: query.search,
        search_agenda_number: None,
        sort_by: query.sort_by.unwrap_or_default(),
        sort_order: query.sort_order.unwrap_or(SortOrder::Desc),
    };
    let (items, total, page, limit) = list_incoming::execute(&state, filter).await?;
    Ok(with_actor_names(&state, PaginatedResponse::new(items, total, page, limit)).await)
}

#[utoipa::path(
    post,
    path = "/correspondence/incoming-letters",
    tag = "Correspondence Incoming Letters",
    request_body = CreateIncomingLetterInput,
    responses(
        (status = 201, body = ApiResponse<IncomingLetter>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_incoming_letter(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Json(input): Json<CreateIncomingLetterInput>,
) -> Result<ApiResponse<IncomingLetter>, AppError> {
    assert_permissions(&user, &["correspondence-incoming.create"])?;
    let created = create_incoming::execute(&state, &user, input).await?;
    Ok(with_actor_names(&state, ApiResponse::created(created)).await)
}

#[utoipa::path(
    get,
    path = "/correspondence/incoming-letters/{id}",
    tag = "Correspondence Incoming Letters",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<IncomingLetter>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_incoming_letter(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<IncomingLetter>, AppError> {
    assert_permissions(&user, &["correspondence-incoming.read"])?;
    let letter = get_incoming::execute(&state, id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(letter)).await)
}

#[utoipa::path(
    patch,
    path = "/correspondence/incoming-letters/{id}",
    tag = "Correspondence Incoming Letters",
    params(("id" = Uuid, Path)),
    request_body = UpdateIncomingLetterInput,
    responses(
        (status = 200, body = ApiResponse<IncomingLetter>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_incoming_letter(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateIncomingLetterInput>,
) -> Result<ApiResponse<IncomingLetter>, AppError> {
    assert_permissions(&user, &["correspondence-incoming.update"])?;
    let updated = update_incoming::execute(&state, &user, id, input).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(updated)).await)
}

#[utoipa::path(
    delete,
    path = "/correspondence/incoming-letters/{id}",
    tag = "Correspondence Incoming Letters",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Incoming letter deleted"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_incoming_letter(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["correspondence-incoming.delete"])?;
    delete_incoming::execute(&state, &user, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
