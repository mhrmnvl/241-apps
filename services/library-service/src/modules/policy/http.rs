use axum::extract::{Path, State};
use axum::routing::{get, patch};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::response::ApiResponse;

use crate::modules::policy::domain::{BorrowerType, LibraryPolicy, UpdatePolicyInput};
use crate::modules::policy::{list_policies, update_policy};
use crate::state::LibraryState;

pub(crate) fn router() -> Router<LibraryState> {
    Router::new()
        .route("/library/policies", get(handle_list_policies))
        .route(
            "/library/policies/{borrower_type}",
            patch(handle_update_policy),
        )
}

#[utoipa::path(
    get,
    path = "/library/policies",
    tag = "Library Policies",
    responses((status = 200, body = ApiResponse<Vec<LibraryPolicy>>))
)]
pub(crate) async fn handle_list_policies(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
) -> Result<ApiResponse<Vec<LibraryPolicy>>, AppError> {
    assert_permissions(&user, &["library-policies.read"])?;
    Ok(ApiResponse::ok(list_policies(&state.pool).await?))
}

#[utoipa::path(
    patch,
    path = "/library/policies/{borrowerType}",
    tag = "Library Policies",
    params(("borrowerType" = BorrowerType, Path)),
    request_body = UpdatePolicyInput,
    responses((status = 200, body = ApiResponse<LibraryPolicy>))
)]
pub(crate) async fn handle_update_policy(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(raw_type): Path<String>,
    Json(input): Json<UpdatePolicyInput>,
) -> Result<ApiResponse<LibraryPolicy>, AppError> {
    assert_permissions(&user, &["library-policies.manage"])?;
    let borrower_type = BorrowerType::from_path(&raw_type)?;
    let actor_id = user.user_uuid()?;
    let updated = update_policy(&state.pool, borrower_type, input, actor_id).await?;
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(user.user_id),
            action: "library.policy.updated".to_owned(),
            resource: "library_policy".to_owned(),
            resource_id: None,
            metadata: serde_json::to_value(&updated).ok(),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
    Ok(ApiResponse::ok(updated))
}
