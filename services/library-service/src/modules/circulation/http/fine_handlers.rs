use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use jiff::civil::Date;
use serde::Deserialize;
use service_kit::access_control::assert_permissions;
use service_kit::actor_names::with_actor_names;
use service_kit::audit_log::audit;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::pagination::PaginationParams;
use service_kit::response::{ApiResponse, PaginatedResponse};
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::circulation::domain::{CollectedFines, FineStatus, LoanFine};
use crate::modules::circulation::use_cases::manage_fines::{
    WaiveFineInput, collected_fines, list_fines, pay_fine, waive_fine,
};
use crate::state::LibraryState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListFinesQuery {
    pub status: Option<FineStatus>,
    pub borrower_user_id: Option<Uuid>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CollectedFinesQuery {
    pub from_date: Date,
    pub to_date: Date,
}

pub(super) fn router() -> Router<LibraryState> {
    Router::new()
        .route("/library/fines", get(handle_list_fines))
        .route("/library/fines/collected", get(handle_collected_fines))
        .route("/library/fines/{id}/pay", post(handle_pay_fine))
        .route("/library/fines/{id}/waive", post(handle_waive_fine))
}

#[utoipa::path(
    get,
    path = "/library/fines",
    tag = "Library Fines",
    params(ListFinesQuery),
    responses((status = 200, body = PaginatedResponse<LoanFine>))
)]
pub(crate) async fn handle_list_fines(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Query(query): Query<ListFinesQuery>,
) -> Result<PaginatedResponse<LoanFine>, AppError> {
    assert_permissions(&user, &["library-fines.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let res = list_fines(&state.pool, query.status, query.borrower_user_id, page).await?;
    Ok(with_actor_names(
        &state,
        PaginatedResponse::new(res.items, res.total, page.page, page.limit),
    )
    .await)
}

#[utoipa::path(
    get,
    path = "/library/fines/collected",
    tag = "Library Fines",
    params(CollectedFinesQuery),
    responses((status = 200, body = ApiResponse<CollectedFines>))
)]
pub(crate) async fn handle_collected_fines(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Query(query): Query<CollectedFinesQuery>,
) -> Result<ApiResponse<CollectedFines>, AppError> {
    assert_permissions(&user, &["library-fines.read"])?;
    Ok(ApiResponse::ok(
        collected_fines(&state.pool, &state.tz, query.from_date, query.to_date).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/library/fines/{id}/pay",
    tag = "Library Fines",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = ApiResponse<LoanFine>))
)]
pub(crate) async fn handle_pay_fine(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<LoanFine>, AppError> {
    assert_permissions(&user, &["library-fines.manage"])?;
    let actor = user.user_uuid()?;
    let fine = pay_fine(&state.pool, id, actor).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "library-fines.pay",
        Some(fine.id.to_string()),
        None,
    )
    .await;
    Ok(with_actor_names(&state, ApiResponse::ok(fine)).await)
}

#[utoipa::path(
    post,
    path = "/library/fines/{id}/waive",
    tag = "Library Fines",
    params(("id" = Uuid, Path)),
    request_body = WaiveFineInput,
    responses((status = 200, body = ApiResponse<LoanFine>))
)]
pub(crate) async fn handle_waive_fine(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(id): Path<Uuid>,
    Json(input): Json<WaiveFineInput>,
) -> Result<ApiResponse<LoanFine>, AppError> {
    assert_permissions(&user, &["library-fines.manage"])?;
    let actor = user.user_uuid()?;
    let fine = waive_fine(&state.pool, id, actor, input).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "library-fines.waive",
        Some(fine.id.to_string()),
        None,
    )
    .await;
    Ok(with_actor_names(&state, ApiResponse::ok(fine)).await)
}
