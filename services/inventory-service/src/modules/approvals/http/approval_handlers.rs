use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::write_approval_audit;
use crate::modules::approvals::domain::{
    ApprovalProcessAction, ApprovalProcessResultDto, PendingApprovalDto, PendingApprovalsQuery,
};
use crate::modules::approvals::use_cases::{ApproveActionInput, list_pending, process_approval};
use crate::state::InventoryState;

pub(super) fn router() -> Router<InventoryState> {
    Router::new()
        .route("/inventory/approvals", get(handle_list_pending_approvals))
        .route(
            "/inventory/approvals/{id}/action",
            post(handle_process_approval),
        )
}

#[utoipa::path(
    get,
    path = "/inventory/approvals",
    tag = "Inventory Approvals",
    params(PendingApprovalsQuery),
    responses(
        (status = 200, body = PaginatedResponse<PendingApprovalDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_pending_approvals(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Query(query): Query<PendingApprovalsQuery>,
) -> Result<PaginatedResponse<PendingApprovalDto>, AppError> {
    assert_permissions(&user, &["inventory-approvals.read"])?;
    let (items, total, page, limit) = list_pending::execute(&state.pool, query).await?;
    Ok(PaginatedResponse::new(items, total, page, limit))
}

#[utoipa::path(
    post,
    path = "/inventory/approvals/{id}/action",
    tag = "Inventory Approvals",
    params(("id" = Uuid, Path)),
    request_body = ApproveActionInput,
    responses(
        (status = 200, body = ApiResponse<ApprovalProcessResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_process_approval(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
    Json(input): Json<ApproveActionInput>,
) -> Result<ApiResponse<ApprovalProcessResultDto>, AppError> {
    assert_permissions(&user, &["inventory-approvals.update"])?;
    let caller_id = user.user_uuid()?;
    let result = process_approval::execute(&state.pool, id, caller_id, input).await?;
    let audit_action = if result.action == ApprovalProcessAction::Reject {
        "inventory_approval.reject"
    } else {
        "inventory_approval.approve"
    };
    write_approval_audit(&state, user.user_id, audit_action, "inventory_approval", id).await;
    Ok(ApiResponse::ok(result))
}
