use axum::extract::{Path, Query, State};
use axum::routing::{get, patch};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::funds::dto::{
    CreateCategoryRequest, ListCategoriesQuery, SetCategoryStatusRequest, TransactionCategoryDto,
    UpdateCategoryRequest,
};
use crate::modules::funds::use_cases;
use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route("/finance-funds/categories", get(handle_list_all_categories))
        .route(
            "/finance-funds/{fundId}/categories",
            get(handle_list_categories).post(handle_create_category),
        )
        .route(
            "/finance-funds/{fundId}/categories/{categoryId}/status",
            patch(handle_set_category_status),
        )
        .route(
            "/finance-funds/{fundId}/categories/{categoryId}",
            patch(handle_update_category),
        )
}

#[utoipa::path(
    get,
    path = "/finance-funds/categories",
    tag = "Finance Funds",
    summary = "Categories of every fund",
    params(ListCategoriesQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<TransactionCategoryDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_all_categories(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListCategoriesQuery>,
) -> Result<ApiResponse<Vec<TransactionCategoryDto>>, AppError> {
    assert_permissions(&user, &["finance-funds.read"])?;
    let items = use_cases::list_categories::execute(&state, None, query).await?;
    Ok(ApiResponse::ok(items))
}

#[utoipa::path(
    get,
    path = "/finance-funds/{fundId}/categories",
    tag = "Finance Funds",
    params(("fundId" = Uuid, Path), ListCategoriesQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<TransactionCategoryDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_categories(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(fund_id): Path<Uuid>,
    Query(query): Query<ListCategoriesQuery>,
) -> Result<ApiResponse<Vec<TransactionCategoryDto>>, AppError> {
    assert_permissions(&user, &["finance-funds.read"])?;
    let items = use_cases::list_categories::execute(&state, Some(fund_id), query).await?;
    Ok(ApiResponse::ok(items))
}

#[utoipa::path(
    post,
    path = "/finance-funds/{fundId}/categories",
    tag = "Finance Funds",
    params(("fundId" = Uuid, Path)),
    request_body = CreateCategoryRequest,
    responses(
        (status = 201, body = ApiResponse<TransactionCategoryDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_category(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(fund_id): Path<Uuid>,
    Json(body): Json<CreateCategoryRequest>,
) -> Result<ApiResponse<TransactionCategoryDto>, AppError> {
    assert_permissions(&user, &["finance-funds.manage"])?;
    let created = use_cases::create_category::execute(&state, fund_id, body).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/finance-funds/{fundId}/categories/{categoryId}/status",
    tag = "Finance Funds",
    params(("fundId" = Uuid, Path), ("categoryId" = Uuid, Path)),
    request_body = SetCategoryStatusRequest,
    responses(
        (status = 200, body = ApiResponse<TransactionCategoryDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_set_category_status(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path((fund_id, category_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<SetCategoryStatusRequest>,
) -> Result<ApiResponse<TransactionCategoryDto>, AppError> {
    assert_permissions(&user, &["finance-funds.manage"])?;
    let updated =
        use_cases::set_category_status::execute(&state, fund_id, category_id, body.is_active)
            .await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    patch,
    path = "/finance-funds/{fundId}/categories/{categoryId}",
    tag = "Finance Funds",
    params(("fundId" = Uuid, Path), ("categoryId" = Uuid, Path)),
    request_body = UpdateCategoryRequest,
    responses(
        (status = 200, body = ApiResponse<TransactionCategoryDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_category(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path((fund_id, category_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<UpdateCategoryRequest>,
) -> Result<ApiResponse<TransactionCategoryDto>, AppError> {
    assert_permissions(&user, &["finance-funds.manage"])?;
    let updated = use_cases::update_category::execute(&state, fund_id, category_id, body).await?;
    Ok(ApiResponse::ok(updated))
}
