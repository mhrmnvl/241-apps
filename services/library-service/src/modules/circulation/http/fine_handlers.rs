use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;
use platform_core::profiles::with_actor_names;
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::circulation::domain::{FineStatus, LoanFine};
use crate::modules::circulation::use_cases::manage_fines::{
    WaiveFineInput, list_fines, pay_fine, waive_fine,
};
use crate::state::LibraryState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct ListFinesQuery {
    pub status: Option<FineStatus>,
    pub borrower_user_id: Option<Uuid>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

pub(super) fn router() -> Router<LibraryState> {
    Router::new()
        .route("/library/fines", get(handle_list_fines))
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
    .normalize();
    let res = list_fines(&state.pool, query.status, query.borrower_user_id, page).await?;
    Ok(with_actor_names(
        &state,
        PaginatedResponse::new(res.items, res.total, page.page, page.limit),
    )
    .await)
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
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(user.user_id),
            action: "library.fine.paid".to_owned(),
            resource: "loan_fine".to_owned(),
            resource_id: Some(fine.id.to_string()),
            metadata: None,
            ip_address: None,
            user_agent: None,
        },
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
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(user.user_id),
            action: "library.fine.waived".to_owned(),
            resource: "loan_fine".to_owned(),
            resource_id: Some(fine.id.to_string()),
            metadata: None,
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
    Ok(with_actor_names(&state, ApiResponse::ok(fine)).await)
}
