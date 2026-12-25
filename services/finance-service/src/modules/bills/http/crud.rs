use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::bills::dto::{
    BulkSppRequest, BulkSppResponse, IssueBillRequest, ListBillsQuery, StudentBillDto,
};
use crate::modules::bills::use_cases;
use crate::state::FinanceState;

#[utoipa::path(
    get,
    path = "/finance-bills",
    tag = "Finance Bills",
    params(ListBillsQuery),
    responses(
        (status = 200, body = PaginatedResponse<StudentBillDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_bills(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListBillsQuery>,
) -> Result<PaginatedResponse<StudentBillDto>, AppError> {
    assert_permissions(&user, &["finance-bills.read"])?;
    let page = use_cases::list::execute(&state, query).await?;
    Ok(with_actor_names(&state, page).await)
}

#[utoipa::path(
    get,
    path = "/finance-bills/{id}",
    tag = "Finance Bills",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<StudentBillDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_bill(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<StudentBillDto>, AppError> {
    assert_permissions(&user, &["finance-bills.read"])?;
    let bill = use_cases::get::execute(&state, id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(bill)).await)
}

#[utoipa::path(
    post,
    path = "/finance-bills",
    tag = "Finance Bills",
    request_body = IssueBillRequest,
    responses(
        (status = 201, body = ApiResponse<StudentBillDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_issue_bill(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<IssueBillRequest>,
) -> Result<ApiResponse<StudentBillDto>, AppError> {
    assert_permissions(&user, &["finance-bills.create"])?;
    let actor_id = user.user_uuid()?;
    let created = use_cases::issue::execute(&state, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::created(created)).await)
}

#[utoipa::path(
    post,
    path = "/finance-bills/bulk-spp",
    tag = "Finance Bills",
    request_body = BulkSppRequest,
    responses(
        (status = 201, body = ApiResponse<BulkSppResponse>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_bulk_spp(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<BulkSppRequest>,
) -> Result<ApiResponse<BulkSppResponse>, AppError> {
    assert_permissions(&user, &["finance-bills.create"])?;
    let actor_id = user.user_uuid()?;
    let result = use_cases::bulk_spp::execute(&state, body, actor_id).await?;
    Ok(ApiResponse::created(result))
}
