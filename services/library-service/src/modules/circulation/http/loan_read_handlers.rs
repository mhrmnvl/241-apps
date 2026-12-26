use axum::Router;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use serde::Deserialize;
use service_kit::access_control::assert_permissions;
use service_kit::actor_names::with_actor_names;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::pagination::{PaginationParams, SortOrder};
use service_kit::response::{ApiResponse, PaginatedResponse};
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::circulation::domain::{BookLoan, LoanSortBy, LoanStatus};
use crate::modules::circulation::dto::ListLoansFilter;
use crate::modules::circulation::use_cases::list_loans::{get_loan, list_loans};
use crate::modules::policy::domain::BorrowerType;
use crate::state::LibraryState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListLoansQuery {
    pub status: Option<LoanStatus>,
    pub overdue_only: Option<bool>,
    pub borrower_user_id: Option<Uuid>,
    pub borrower_type: Option<BorrowerType>,
    pub search: Option<String>,
    pub sort_by: Option<LoanSortBy>,
    pub sort_order: Option<SortOrder>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

pub(super) fn router() -> Router<LibraryState> {
    Router::new()
        .route("/library/loans", get(handle_list_loans))
        .route("/library/loans/{id}", get(handle_get_loan))
}

#[utoipa::path(
    get,
    path = "/library/loans",
    tag = "Library Circulation",
    params(ListLoansQuery),
    responses((status = 200, body = PaginatedResponse<BookLoan>))
)]
pub(crate) async fn handle_list_loans(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Query(query): Query<ListLoansQuery>,
) -> Result<PaginatedResponse<BookLoan>, AppError> {
    assert_permissions(&user, &["library-loans.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListLoansFilter {
        status: query.status,
        overdue_only: query.overdue_only.unwrap_or(false),
        borrower_user_id: query.borrower_user_id,
        borrower_type: query.borrower_type,
        search: query.search,
        sort_by: query.sort_by.unwrap_or_default(),
        sort_order: query.sort_order.unwrap_or(SortOrder::Desc),
    };
    let res = list_loans(&state.pool, &state.tz, &filter, page).await?;
    Ok(with_actor_names(
        &state,
        PaginatedResponse::new(res.items, res.total, page.page, page.limit),
    )
    .await)
}

#[utoipa::path(
    get,
    path = "/library/loans/{id}",
    tag = "Library Circulation",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = ApiResponse<BookLoan>))
)]
pub(crate) async fn handle_get_loan(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<BookLoan>, AppError> {
    assert_permissions(&user, &["library-loans.read"])?;
    let loan = get_loan(&state.pool, &state.tz, id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(loan)).await)
}
