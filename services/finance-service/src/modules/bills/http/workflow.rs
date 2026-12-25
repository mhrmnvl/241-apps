use axum::Json;
use axum::extract::{Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::bills::dto::{AdjustBillRequest, StudentBillDto, VoidBillRequest};
use crate::modules::bills::use_cases;
use crate::state::FinanceState;

#[utoipa::path(
    post,
    path = "/finance-bills/{id}/adjust",
    tag = "Finance Bills",
    params(("id" = Uuid, Path)),
    request_body = AdjustBillRequest,
    responses(
        (status = 200, body = ApiResponse<StudentBillDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_adjust_bill(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<AdjustBillRequest>,
) -> Result<ApiResponse<StudentBillDto>, AppError> {
    assert_permissions(&user, &["finance-bills.adjust"])?;
    let actor_id = user.user_uuid()?;
    let updated = use_cases::adjust::execute(&state, id, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(updated)).await)
}

#[utoipa::path(
    post,
    path = "/finance-bills/{id}/void",
    tag = "Finance Bills",
    params(("id" = Uuid, Path)),
    request_body = VoidBillRequest,
    responses(
        (status = 200, body = ApiResponse<StudentBillDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_void_bill(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<VoidBillRequest>,
) -> Result<ApiResponse<StudentBillDto>, AppError> {
    assert_permissions(&user, &["finance-bills.void"])?;
    let actor_id = user.user_uuid()?;
    let voided = use_cases::void::execute(&state, id, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(voided)).await)
}
