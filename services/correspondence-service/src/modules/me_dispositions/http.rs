use axum::extract::{Path, Query, State};
use axum::response::Response;
use axum::routing::get;
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::incoming::domain::DispositionStatus;
use crate::modules::me_dispositions::domain::{
    ListMyDispositionsFilter, MyDisposition, UpdateMyDispositionInput,
};
use crate::modules::me_dispositions::use_cases::{
    download_mine_file, get_mine, list_mine, update_mine,
};
use crate::shared::upload::attachment_binary_response;
use crate::state::CorrespondenceState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListMyDispositionsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub status: Option<DispositionStatus>,
    pub search: Option<String>,
}

pub(crate) fn router() -> Router<CorrespondenceState> {
    Router::new()
        .route(
            "/correspondence/me/dispositions",
            get(handle_list_my_dispositions),
        )
        .route(
            "/correspondence/me/dispositions/{id}",
            get(handle_get_my_disposition).patch(handle_update_my_disposition),
        )
        .route(
            "/correspondence/me/dispositions/{id}/incoming-file",
            get(handle_download_my_disposition_file),
        )
}

#[utoipa::path(
    get,
    path = "/correspondence/me/dispositions",
    tag = "Correspondence My Dispositions",
    params(ListMyDispositionsQuery),
    responses(
        (status = 200, body = PaginatedResponse<MyDisposition>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_my_dispositions(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Query(query): Query<ListMyDispositionsQuery>,
) -> Result<PaginatedResponse<MyDisposition>, AppError> {
    assert_permissions(&user, &["correspondence-dispositions.read-own"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListMyDispositionsFilter {
        page: page.page,
        limit: page.limit,
        offset: page.offset,
        status: query.status,
        search: query.search,
        search_agenda_number: None,
    };
    let (items, total, page, limit) = list_mine::execute(&state, &user, filter).await?;
    Ok(with_actor_names(&state, PaginatedResponse::new(items, total, page, limit)).await)
}

#[utoipa::path(
    get,
    path = "/correspondence/me/dispositions/{id}",
    tag = "Correspondence My Dispositions",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<MyDisposition>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_my_disposition(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<MyDisposition>, AppError> {
    assert_permissions(&user, &["correspondence-dispositions.read-own"])?;
    let item = get_mine::execute(&state, &user, id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(item)).await)
}

#[utoipa::path(
    patch,
    path = "/correspondence/me/dispositions/{id}",
    tag = "Correspondence My Dispositions",
    params(("id" = Uuid, Path)),
    request_body = UpdateMyDispositionInput,
    responses(
        (status = 200, body = ApiResponse<MyDisposition>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_my_disposition(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateMyDispositionInput>,
) -> Result<ApiResponse<MyDisposition>, AppError> {
    assert_permissions(&user, &["correspondence-dispositions.update-own"])?;
    let updated = update_mine::execute(&state, &user, id, input).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(updated)).await)
}

#[utoipa::path(
    get,
    path = "/correspondence/me/dispositions/{id}/incoming-file",
    tag = "Correspondence My Dispositions",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, description = "Incoming letter scan file bytes for assigned disposition", content_type = "application/octet-stream"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_download_my_disposition_file(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["correspondence-dispositions.read-own"])?;
    let (object, original_name) = download_mine_file::execute(&state, &user, id).await?;
    Ok(attachment_binary_response(object, &original_name))
}
