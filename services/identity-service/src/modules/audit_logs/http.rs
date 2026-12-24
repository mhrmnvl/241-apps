use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::{ApiResponse, PaginatedResponse};

use crate::modules::audit_logs::domain::{
    AuditLogEntryResponseDto, AuditLogStatsResponseDto, IngestAuditLogDto, ListAuditLogsQuery,
};
use crate::modules::audit_logs::use_cases::{
    get_summary, ingest::record_audit_log, list_audit_logs,
};
use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    Router::new()
        .route("/audit-logs", get(handle_list).post(handle_ingest))
        .route("/audit-logs/summary", get(handle_summary))
}

#[utoipa::path(
    get,
    path = "/audit-logs",
    operation_id = "list_audit_logs",
    tag = "Audit Logs",
    security(("bearer_auth" = [])),
    params(ListAuditLogsQuery),
    responses((status = 200, body = PaginatedResponse<AuditLogEntryResponseDto>), (status = 401), (status = 403))
)]
pub async fn handle_list(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Query(query): Query<ListAuditLogsQuery>,
) -> Result<PaginatedResponse<AuditLogEntryResponseDto>, AppError> {
    assert_permissions(&user, &["audit-logs.read"])?;
    let paging = query.pagination().validated()?;
    let (items, total) = list_audit_logs::execute(&state.pool, &query).await?;
    Ok(PaginatedResponse::new(
        items,
        total,
        paging.page,
        paging.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/audit-logs/summary",
    operation_id = "get_audit_logs_summary",
    tag = "Audit Logs",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<AuditLogStatsResponseDto>), (status = 401), (status = 403))
)]
pub async fn handle_summary(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
) -> Result<ApiResponse<AuditLogStatsResponseDto>, AppError> {
    assert_permissions(&user, &["audit-logs.read"])?;
    Ok(ApiResponse::ok(get_summary::execute(&state.pool).await?))
}

#[utoipa::path(
    post,
    path = "/audit-logs",
    operation_id = "ingest_audit_log",
    tag = "Audit Logs",
    security(("provisioning_token" = [])),
    request_body = IngestAuditLogDto,
    responses(
        (status = 201, body = ApiResponse<AuditLogEntryResponseDto>),
        (status = 401)
    )
)]
pub async fn handle_ingest(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Json(dto): Json<IngestAuditLogDto>,
) -> Result<ApiResponse<AuditLogEntryResponseDto>, AppError> {
    Ok(ApiResponse::created(
        record_audit_log(&state.pool, &dto).await?,
    ))
}
