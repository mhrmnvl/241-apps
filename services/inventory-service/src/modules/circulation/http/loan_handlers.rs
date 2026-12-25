use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::write_circulation_audit;
use crate::modules::circulation::domain::{InventoryLoanDto, LoanListQuery};
use crate::modules::circulation::use_cases::{
    CreateLoanInput, ReturnLoanInput, create_loan, get_loan, list_loans, return_loan,
};
use crate::state::InventoryState;

pub(super) fn router() -> Router<InventoryState> {
    Router::new()
        .route(
            "/inventory/loans",
            get(handle_list_loans).post(handle_create_loan),
        )
        .route("/inventory/loans/{id}", get(handle_get_loan))
        .route("/inventory/loans/{id}/return", post(handle_return_loan))
}

#[utoipa::path(
    get,
    path = "/inventory/loans",
    tag = "Inventory Circulation",
    params(LoanListQuery),
    responses(
        (status = 200, body = PaginatedResponse<InventoryLoanDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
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
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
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
    write_circulation_audit(
        &state,
        user.user_id,
        "inventory_loan.create",
        "inventory_loan",
        created.id,
    )
    .await;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    get,
    path = "/inventory/loans/{id}",
    tag = "Inventory Circulation",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<InventoryLoanDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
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
    path = "/inventory/loans/{id}/return",
    tag = "Inventory Circulation",
    params(("id" = Uuid, Path)),
    request_body = ReturnLoanInput,
    responses(
        (status = 200, body = ApiResponse<InventoryLoanDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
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
    write_circulation_audit(
        &state,
        user.user_id,
        "inventory_loan.return",
        "inventory_loan",
        returned.id,
    )
    .await;
    Ok(ApiResponse::ok(returned))
}
