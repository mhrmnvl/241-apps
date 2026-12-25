use axum::Router;
use axum::extract::{Query, State};
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::pagination::{PaginationParams, SortOrder};
use platform_core::response::PaginatedResponse;
use serde::Deserialize;
use utoipa::IntoParams;

use crate::modules::circulation::domain::{BookLoan, FineStatus, LoanFine, LoanSortBy, LoanStatus};
use crate::modules::circulation::{ListLoansFilter, list_fines, list_loans};
use crate::state::LibraryState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MyLoansQuery {
    pub status: Option<LoanStatus>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MyFinesQuery {
    pub status: Option<FineStatus>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

pub(super) fn router() -> Router<LibraryState> {
    Router::new()
        .route("/me/library/loans", get(handle_my_loans))
        .route("/me/library/fines", get(handle_my_fines))
}

#[utoipa::path(
    get,
    path = "/me/library/loans",
    tag = "My Library",
    params(MyLoansQuery),
    responses((status = 200, body = PaginatedResponse<BookLoan>))
)]
pub(crate) async fn handle_my_loans(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Query(query): Query<MyLoansQuery>,
) -> Result<PaginatedResponse<BookLoan>, AppError> {
    assert_permissions(&user, &["library-loans.read-own"])?;
    let caller_id = user.user_uuid()?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListLoansFilter {
        status: query.status,
        overdue_only: false,
        borrower_user_id: Some(caller_id),
        borrower_type: None,
        search: None,
        sort_by: LoanSortBy::BorrowedAt,
        sort_order: SortOrder::Desc,
    };
    let res = list_loans(&state.pool, &state.tz, &filter, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/me/library/fines",
    tag = "My Library",
    params(MyFinesQuery),
    responses((status = 200, body = PaginatedResponse<LoanFine>))
)]
pub(crate) async fn handle_my_fines(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Query(query): Query<MyFinesQuery>,
) -> Result<PaginatedResponse<LoanFine>, AppError> {
    assert_permissions(&user, &["library-loans.read-own"])?;
    let caller_id = user.user_uuid()?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let res = list_fines(&state.pool, query.status, Some(caller_id), page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}
