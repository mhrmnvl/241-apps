use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::fee_configs::dto::{
    CreateStudentFeeConcessionRequest, ListStudentFeeConcessionsQuery, StudentFeeConcessionDto,
    UpdateStudentFeeConcessionRequest,
};
use crate::modules::fee_configs::use_cases;
use crate::state::FinanceState;

#[utoipa::path(
    get,
    path = "/finance-fee-configs/concessions",
    tag = "Finance Fee Configs",
    params(ListStudentFeeConcessionsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<StudentFeeConcessionDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_concessions(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListStudentFeeConcessionsQuery>,
) -> Result<ApiResponse<Vec<StudentFeeConcessionDto>>, AppError> {
    assert_permissions(&user, &["finance-fee-configs.read"])?;
    let rows = use_cases::list_concessions::execute(&state, query).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(rows)).await)
}

#[utoipa::path(
    post,
    path = "/finance-fee-configs/concessions",
    tag = "Finance Fee Configs",
    request_body = CreateStudentFeeConcessionRequest,
    responses(
        (status = 201, body = ApiResponse<StudentFeeConcessionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_concession(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<CreateStudentFeeConcessionRequest>,
) -> Result<ApiResponse<StudentFeeConcessionDto>, AppError> {
    assert_permissions(&user, &["finance-fee-configs.manage"])?;
    let actor_id = user.user_uuid()?;
    let created = use_cases::create_concession::execute(&state, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::created(created)).await)
}

#[utoipa::path(
    patch,
    path = "/finance-fee-configs/concessions/{id}",
    tag = "Finance Fee Configs",
    params(("id" = Uuid, Path)),
    request_body = UpdateStudentFeeConcessionRequest,
    responses(
        (status = 200, body = ApiResponse<StudentFeeConcessionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_concession(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateStudentFeeConcessionRequest>,
) -> Result<ApiResponse<StudentFeeConcessionDto>, AppError> {
    assert_permissions(&user, &["finance-fee-configs.manage"])?;
    let actor_id = user.user_uuid()?;
    let updated = use_cases::update_concession::execute(&state, id, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(updated)).await)
}
