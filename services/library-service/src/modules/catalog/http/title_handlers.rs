use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::pagination::{PaginationParams, SortOrder};
use service_kit::response::{ApiResponse, PaginatedResponse};
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::catalog::domain::{BookTitle, TitleSortBy};
use crate::modules::catalog::dto::{CreateTitleInput, ListTitlesFilter, UpdateTitleInput};
use crate::modules::catalog::use_cases::manage_titles::{
    create_title, delete_title, get_title, list_titles, update_title,
};
use crate::state::LibraryState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListTitlesQuery {
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub available_only: Option<bool>,
    pub sort_by: Option<TitleSortBy>,
    pub sort_order: Option<SortOrder>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

pub(super) fn router() -> Router<LibraryState> {
    Router::new()
        .route(
            "/library/titles",
            get(handle_list_titles).post(handle_create_title),
        )
        .route(
            "/library/titles/{id}",
            get(handle_get_title)
                .patch(handle_update_title)
                .delete(handle_delete_title),
        )
}

#[utoipa::path(
    get,
    path = "/library/titles",
    tag = "Library Catalog",
    params(ListTitlesQuery),
    responses((status = 200, body = PaginatedResponse<BookTitle>))
)]
pub(crate) async fn handle_list_titles(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Query(query): Query<ListTitlesQuery>,
) -> Result<PaginatedResponse<BookTitle>, AppError> {
    assert_permissions(&user, &["library-catalog.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListTitlesFilter {
        search: query.search,
        category_id: query.category_id,
        available_only: query.available_only.unwrap_or(false),
        sort_by: query.sort_by.unwrap_or_default(),
        sort_order: query.sort_order.unwrap_or_default(),
    };
    let res = list_titles(&state.pool, &filter, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/library/titles/{id}",
    tag = "Library Catalog",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = ApiResponse<BookTitle>))
)]
pub(crate) async fn handle_get_title(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<BookTitle>, AppError> {
    assert_permissions(&user, &["library-catalog.read"])?;
    Ok(ApiResponse::ok(get_title(&state.pool, id).await?))
}

#[utoipa::path(
    post,
    path = "/library/titles",
    tag = "Library Catalog",
    request_body = CreateTitleInput,
    responses((status = 201, body = ApiResponse<BookTitle>))
)]
pub(crate) async fn handle_create_title(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Json(input): Json<CreateTitleInput>,
) -> Result<ApiResponse<BookTitle>, AppError> {
    assert_permissions(&user, &["library-catalog.manage"])?;
    Ok(ApiResponse::created(
        create_title(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/library/titles/{id}",
    tag = "Library Catalog",
    params(("id" = Uuid, Path)),
    request_body = UpdateTitleInput,
    responses((status = 200, body = ApiResponse<BookTitle>))
)]
pub(crate) async fn handle_update_title(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateTitleInput>,
) -> Result<ApiResponse<BookTitle>, AppError> {
    assert_permissions(&user, &["library-catalog.manage"])?;
    Ok(ApiResponse::ok(update_title(&state.pool, id, input).await?))
}

#[utoipa::path(
    delete,
    path = "/library/titles/{id}",
    tag = "Library Catalog",
    params(("id" = Uuid, Path)),
    responses((status = 204))
)]
pub(crate) async fn handle_delete_title(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["library-catalog.manage"])?;
    delete_title(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
