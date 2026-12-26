use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::write_circulation_audit;
use crate::modules::circulation::domain::{InventoryLoanDto, LoanListQuery};
use crate::modules::circulation::use_cases::{
    CreateLoanInput, ReturnLoanInput, cancel_loan, create_loan, get_loan, list_loans, return_loan,
};
use crate::state::InventoryState;

pub(super) fn router() -> Router<InventoryState> {
    Router::new()
        .route(
            "/inventory/loans",
            get(handle_list_loans).post(handle_create_loan),
        )
        .route("/inventory/loans/{id}", get(handle_get_loan))
        .route("/inventory/loans/{id}/cancel", post(handle_cancel_loan))
        .route("/inventory/loans/{id}/return", post(handle_return_loan))
}

#[utoipa::path(
    get,
    path = "/inventory/loans",
    tag = "Inventory Circulation",
    params(LoanListQuery),
    responses(
        (status = 200, body = PaginatedResponse<InventoryLoanDto>),
    )
)]
pub(crate) async fn handle_list_loans(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Query(query): Query<LoanListQuery>,
) -> Result<PaginatedResponse<InventoryLoanDto>, AppError> {
    assert_permissions(&user, &["inventory-loans.read"])?;
    let (items, total, page, limit) = list_loans::execute(&state.pool, query).await?;
    Ok(PaginatedResponse::new(items, total, page, limit))
}

#[utoipa::path(
    post,
    path = "/inventory/loans",
    tag = "Inventory Circulation",
    request_body = CreateLoanInput,
    responses(
        (status = 201, body = ApiResponse<InventoryLoanDto>),
    )
)]
pub(crate) async fn handle_create_loan(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Json(input): Json<CreateLoanInput>,
) -> Result<ApiResponse<InventoryLoanDto>, AppError> {
    assert_permissions(&user, &["inventory-loans.create"])?;
    let requester_id = user.user_uuid()?;
    let created = create_loan::execute(&state.pool, &state.tz, requester_id, input).await?;
    write_circulation_audit(&state, user.user_id, "inventory-loans.create", created.id).await;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    get,
    path = "/inventory/loans/{id}",
    tag = "Inventory Circulation",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<InventoryLoanDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_get_loan(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<InventoryLoanDto>, AppError> {
    assert_permissions(&user, &["inventory-loans.read"])?;
    Ok(ApiResponse::ok(get_loan::execute(&state.pool, id).await?))
}

#[utoipa::path(
    post,
    path = "/inventory/loans/{id}/cancel",
    tag = "Inventory Circulation",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<InventoryLoanDto>),
        (status = 403),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_cancel_loan(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<InventoryLoanDto>, AppError> {
    assert_permissions(&user, &["inventory-loans.create"])?;
    let caller_id = user.user_uuid()?;
    let cancelled = cancel_loan::execute(&state.pool, id, caller_id).await?;
    write_circulation_audit(&state, user.user_id, "inventory-loans.cancel", cancelled.id).await;
    Ok(ApiResponse::ok(cancelled))
}

#[utoipa::path(
    post,
    path = "/inventory/loans/{id}/return",
    tag = "Inventory Circulation",
    params(("id" = Uuid, Path)),
    request_body = ReturnLoanInput,
    responses(
        (status = 200, body = ApiResponse<InventoryLoanDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_return_loan(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
    Json(input): Json<ReturnLoanInput>,
) -> Result<ApiResponse<InventoryLoanDto>, AppError> {
    assert_permissions(&user, &["inventory-loans.update"])?;
    let actor_id = user.user_uuid()?;
    let returned = return_loan::execute(&state.pool, &state.tz, actor_id, id, input).await?;
    write_circulation_audit(&state, user.user_id, "inventory-loans.return", returned.id).await;
    Ok(ApiResponse::ok(returned))
}
