use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use platform_core::error::AppError;
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;

use crate::modules::audit_logs::domain::{AuditLogEntryResponseDto, IngestAuditLogDto};
use crate::modules::audit_logs::use_cases::ingest::record_audit_log;
use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    Router::new().route("/audit-logs", post(ingest))
}

#[utoipa::path(
    post,
    path = "/audit-logs",
    tag = "Audit Logs",
    security(("provisioning_token" = [])),
    request_body = IngestAuditLogDto,
    responses(
        (status = 201, body = ApiResponse<AuditLogEntryResponseDto>),
        (status = 401)
    )
)]
pub async fn ingest(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Json(dto): Json<IngestAuditLogDto>,
) -> Result<ApiResponse<AuditLogEntryResponseDto>, AppError> {
    Ok(ApiResponse::created(
        record_audit_log(&state.pool, &dto).await?,
    ))
}
