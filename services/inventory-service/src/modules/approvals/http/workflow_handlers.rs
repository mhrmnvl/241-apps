use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::write_approval_audit;
use crate::modules::approvals::domain::{ApprovalWorkflowDto, RoleUsageDto};
use crate::modules::approvals::use_cases::{
    CreateWorkflowInput, create_workflow, get_role_usage, get_workflow, list_workflows,
};
use crate::state::InventoryState;

pub(super) fn router() -> Router<InventoryState> {
    Router::new()
        .route(
            "/inventory/workflows/role-usage",
            get(handle_get_role_usage),
        )
        .route(
            "/inventory/workflows",
            get(handle_list_workflows).post(handle_create_workflow),
        )
        .route("/inventory/workflows/{id}", get(handle_get_workflow))
}

#[utoipa::path(
    get,
    path = "/inventory/workflows/role-usage",
    tag = "Inventory Approvals",
    responses(
        (status = 200, body = ApiResponse<Vec<RoleUsageDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_role_usage(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
) -> Result<ApiResponse<Vec<RoleUsageDto>>, AppError> {
    assert_permissions(&user, &["roles.read"])?;
    Ok(ApiResponse::ok(get_role_usage::execute(&state.pool).await?))
}

#[utoipa::path(
    get,
    path = "/inventory/workflows",
    tag = "Inventory Approvals",
    responses(
        (status = 200, body = ApiResponse<Vec<ApprovalWorkflowDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_workflows(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
) -> Result<ApiResponse<Vec<ApprovalWorkflowDto>>, AppError> {
    assert_permissions(&user, &["inventory-approvals.read"])?;
    Ok(ApiResponse::ok(list_workflows::execute(&state.pool).await?))
}

#[utoipa::path(
    post,
    path = "/inventory/workflows",
    tag = "Inventory Approvals",
    request_body = CreateWorkflowInput,
    responses(
        (status = 201, body = ApiResponse<ApprovalWorkflowDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_workflow(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Json(input): Json<CreateWorkflowInput>,
) -> Result<ApiResponse<ApprovalWorkflowDto>, AppError> {
    assert_permissions(&user, &["inventory-approvals.create"])?;
    let created = create_workflow::execute(&state.pool, input).await?;
    write_approval_audit(
        &state,
        user.user_id,
        "inventory_workflow.create",
        "inventory_workflow",
        created.id,
    )
    .await;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    get,
    path = "/inventory/workflows/{id}",
    tag = "Inventory Approvals",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ApprovalWorkflowDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_workflow(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ApprovalWorkflowDto>, AppError> {
    assert_permissions(&user, &["inventory-approvals.read"])?;
    Ok(ApiResponse::ok(
        get_workflow::execute(&state.pool, id).await?,
    ))
}
