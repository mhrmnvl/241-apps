use axum::Json;
use axum::extract::{Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::payments::dto::{StudentPaymentDto, VoidPaymentRequest};
use crate::modules::payments::use_cases;
use crate::state::FinanceState;

#[utoipa::path(
    post,
    path = "/finance-payments/{id}/void",
    tag = "Finance Payments",
    params(("id" = Uuid, Path)),
    request_body = VoidPaymentRequest,
    responses(
        (status = 200, body = ApiResponse<StudentPaymentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_void_payment(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<VoidPaymentRequest>,
) -> Result<ApiResponse<StudentPaymentDto>, AppError> {
    assert_permissions(&user, &["finance-payments.void"])?;
    let actor_id = user.user_uuid()?;
    let voided = use_cases::void::execute(&state, id, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(voided)).await)
}
