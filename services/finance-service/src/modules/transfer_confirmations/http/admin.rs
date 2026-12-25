use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::response::Response;
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::transfer_confirmations::dto::{
    ApproveTransferConfirmationRequest, ListTransferConfirmationsQuery,
    RejectTransferConfirmationRequest, TransferConfirmationDto,
};
use crate::modules::transfer_confirmations::use_cases;
use crate::shared::http_headers::attachment_response;
use crate::state::FinanceState;

#[utoipa::path(
    get,
    path = "/finance-payments/transfer-confirmations",
    tag = "Finance Transfer Confirmations",
    params(ListTransferConfirmationsQuery),
    responses(
        (status = 200, body = PaginatedResponse<TransferConfirmationDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_transfer_confirmations(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListTransferConfirmationsQuery>,
) -> Result<PaginatedResponse<TransferConfirmationDto>, AppError> {
    assert_permissions(&user, &["finance-payments.read"])?;
    let page = use_cases::list::execute(&state, query).await?;
    Ok(with_actor_names(&state, page).await)
}

#[utoipa::path(
    get,
    path = "/finance-payments/transfer-confirmations/{id}/proof",
    tag = "Finance Transfer Confirmations",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, description = "Proof file bytes", content_type = "application/octet-stream"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_download_transfer_confirmation_proof(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["finance-payments.read"])?;
    let (proof, obj) = use_cases::download_proof::execute(&state, id, None).await?;
    Ok(attachment_response(
        obj.bytes,
        &proof.mime_type,
        &proof.original_name,
    ))
}

#[utoipa::path(
    post,
    path = "/finance-payments/transfer-confirmations/{id}/approve",
    tag = "Finance Transfer Confirmations",
    params(("id" = Uuid, Path)),
    request_body(content = Option<ApproveTransferConfirmationRequest>, content_type = "application/json"),
    responses(
        (status = 200, body = ApiResponse<TransferConfirmationDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 422, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_approve_transfer_confirmation(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    body: Bytes,
) -> Result<ApiResponse<TransferConfirmationDto>, AppError> {
    assert_permissions(&user, &["finance-payments.create"])?;
    let actor_id = user.user_uuid()?;
    let req = parse_optional_approve_body(&body)?;
    let approved = use_cases::approve::execute(&state, id, req, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(approved)).await)
}

#[utoipa::path(
    post,
    path = "/finance-payments/transfer-confirmations/{id}/reject",
    tag = "Finance Transfer Confirmations",
    params(("id" = Uuid, Path)),
    request_body = RejectTransferConfirmationRequest,
    responses(
        (status = 200, body = ApiResponse<TransferConfirmationDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_reject_transfer_confirmation(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<RejectTransferConfirmationRequest>,
) -> Result<ApiResponse<TransferConfirmationDto>, AppError> {
    assert_permissions(&user, &["finance-payments.create"])?;
    let actor_id = user.user_uuid()?;
    let rejected = use_cases::reject::execute(&state, id, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(rejected)).await)
}

fn parse_optional_approve_body(
    body: &[u8],
) -> Result<ApproveTransferConfirmationRequest, AppError> {
    if body.iter().all(u8::is_ascii_whitespace) {
        return Ok(ApproveTransferConfirmationRequest::default());
    }
    serde_json::from_slice(body).map_err(|_| AppError::unprocessable("INVALID_BODY"))
}
