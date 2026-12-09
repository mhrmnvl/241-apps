use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, put};
use axum::{Json, Router};
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::categories::domain::{
    CategorySequenceResponse, CreateCategoryInput, LetterCategory, LetterCategoryWithSequence,
    SetCategorySequenceInput, UpdateCategoryInput,
};
use crate::modules::categories::use_cases::{
    create_category, delete_category, list_categories, set_sequence, update_category,
};
use crate::state::CorrespondenceState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListCategoriesQuery {
    pub year: Option<i32>,
    pub include_inactive: Option<bool>,
}

pub(crate) fn router() -> Router<CorrespondenceState> {
    Router::new()
        .route(
            "/correspondence/categories",
            get(handle_list_categories).post(handle_create_category),
        )
        .route(
            "/correspondence/categories/{id}",
            patch(handle_update_category).delete(handle_delete_category),
        )
        .route(
            "/correspondence/categories/{id}/sequence",
            put(handle_set_category_sequence),
        )
}

#[utoipa::path(
    get,
    path = "/correspondence/categories",
    tag = "Correspondence Categories",
    params(ListCategoriesQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<LetterCategoryWithSequence>>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_categories(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Query(query): Query<ListCategoriesQuery>,
) -> Result<ApiResponse<Vec<LetterCategoryWithSequence>>, AppError> {
    assert_any_permission(
        &user,
        &[
            "correspondence-categories.read",
            "correspondence-letters.read",
        ],
    )?;
    let categories =
        list_categories::execute(&state, query.year, query.include_inactive.unwrap_or(false))
            .await?;
    Ok(ApiResponse::ok(categories))
}

#[utoipa::path(
    post,
    path = "/correspondence/categories",
    tag = "Correspondence Categories",
    request_body = CreateCategoryInput,
    responses(
        (status = 201, body = ApiResponse<LetterCategory>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_category(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Json(input): Json<CreateCategoryInput>,
) -> Result<ApiResponse<LetterCategory>, AppError> {
    assert_permissions(&user, &["correspondence-categories.manage"])?;
    let created = create_category::execute(&state, &user.user_id, input).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/correspondence/categories/{id}",
    tag = "Correspondence Categories",
    params(("id" = Uuid, Path)),
    request_body = UpdateCategoryInput,
    responses(
        (status = 200, body = ApiResponse<LetterCategory>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_category(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateCategoryInput>,
) -> Result<ApiResponse<LetterCategory>, AppError> {
    assert_permissions(&user, &["correspondence-categories.manage"])?;
    let updated = update_category::execute(&state, &user.user_id, id, input).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/correspondence/categories/{id}",
    tag = "Correspondence Categories",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Kategori surat berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_category(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["correspondence-categories.manage"])?;
    delete_category::execute(&state, &user.user_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    put,
    path = "/correspondence/categories/{id}/sequence",
    tag = "Correspondence Categories",
    params(("id" = Uuid, Path)),
    request_body = SetCategorySequenceInput,
    responses(
        (status = 200, body = ApiResponse<CategorySequenceResponse>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_set_category_sequence(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<SetCategorySequenceInput>,
) -> Result<ApiResponse<CategorySequenceResponse>, AppError> {
    assert_permissions(&user, &["correspondence-categories.manage"])?;
    let updated = set_sequence::execute(&state, &user.user_id, id, input).await?;
    Ok(ApiResponse::ok(updated))
}
