use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::pagination::{PaginationParams, SortOrder};
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::ethics::domain::{
    CreateEthicsRuleInput, EthicsRule, EthicsSeverity, EthicsSortBy, ListEthicsFilter,
    UpdateEthicsRuleInput,
};
use crate::modules::ethics::use_cases::{create, delete, get as get_rule, list, update};
use crate::state::CounselingState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListEthicsQuery {
    pub severity: Option<EthicsSeverity>,
    pub is_active: Option<bool>,
    pub search: Option<String>,
    pub sort_by: Option<EthicsSortBy>,
    pub sort_order: Option<SortOrder>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

pub(crate) fn router() -> Router<CounselingState> {
    Router::new()
        .route(
            "/counseling-ethics",
            get(handle_list_ethics_rules).post(handle_create_ethics_rule),
        )
        .route(
            "/counseling-ethics/{id}",
            get(handle_get_ethics_rule)
                .patch(handle_update_ethics_rule)
                .delete(handle_delete_ethics_rule),
        )
}

#[utoipa::path(
    get,
    path = "/counseling-ethics",
    tag = "Counseling Ethics",
    params(ListEthicsQuery),
    responses((status = 200, body = PaginatedResponse<EthicsRule>))
)]
pub(crate) async fn handle_list_ethics_rules(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Query(query): Query<ListEthicsQuery>,
) -> Result<PaginatedResponse<EthicsRule>, AppError> {
    assert_permissions(&user, &["counseling-ethics.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListEthicsFilter {
        severity: query.severity,
        is_active: query.is_active,
        search: query.search,
        sort_by: query.sort_by.unwrap_or_default(),
        sort_order: query.sort_order.unwrap_or_default(),
    };
    let res = list::execute(&state.pool, &filter, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/counseling-ethics/{id}",
    tag = "Counseling Ethics",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = ApiResponse<EthicsRule>))
)]
pub(crate) async fn handle_get_ethics_rule(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<EthicsRule>, AppError> {
    assert_permissions(&user, &["counseling-ethics.read"])?;
    Ok(ApiResponse::ok(get_rule::execute(&state.pool, id).await?))
}

#[utoipa::path(
    post,
    path = "/counseling-ethics",
    tag = "Counseling Ethics",
    request_body = CreateEthicsRuleInput,
    responses((status = 201, body = ApiResponse<EthicsRule>))
)]
pub(crate) async fn handle_create_ethics_rule(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Json(input): Json<CreateEthicsRuleInput>,
) -> Result<ApiResponse<EthicsRule>, AppError> {
    assert_permissions(&user, &["counseling-ethics.manage"])?;
    let created =
        create::execute(&state.pool, state.audit_log.as_ref(), &user.user_id, input).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/counseling-ethics/{id}",
    tag = "Counseling Ethics",
    params(("id" = Uuid, Path)),
    request_body = UpdateEthicsRuleInput,
    responses((status = 200, body = ApiResponse<EthicsRule>))
)]
pub(crate) async fn handle_update_ethics_rule(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateEthicsRuleInput>,
) -> Result<ApiResponse<EthicsRule>, AppError> {
    assert_permissions(&user, &["counseling-ethics.manage"])?;
    let updated = update::execute(
        &state.pool,
        state.audit_log.as_ref(),
        &user.user_id,
        id,
        input,
    )
    .await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/counseling-ethics/{id}",
    tag = "Counseling Ethics",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = ApiResponse<bool>))
)]
pub(crate) async fn handle_delete_ethics_rule(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<bool>, AppError> {
    assert_permissions(&user, &["counseling-ethics.manage"])?;
    delete::execute(&state.pool, state.audit_log.as_ref(), &user.user_id, id).await?;
    Ok(ApiResponse::ok(true))
}
