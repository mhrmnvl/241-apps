use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::budgets::dto::{
    BudgetPlanDto, CreateBudgetPlanRequest, ListBudgetPlansQuery, UpdateBudgetPlanRequest,
};
use crate::modules::budgets::use_cases;
use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route(
            "/finance-budgets",
            get(handle_list_budget_plans).post(handle_create_budget_plan),
        )
        .route(
            "/finance-budgets/{id}",
            get(handle_get_budget_plan).patch(handle_update_budget_plan),
        )
        .route(
            "/finance-budgets/{id}/approve",
            post(handle_approve_budget_plan),
        )
        .route(
            "/finance-budgets/{id}/revise",
            post(handle_revise_budget_plan),
        )
}

#[utoipa::path(
    get,
    path = "/finance-budgets",
    tag = "Finance Budgets",
    params(ListBudgetPlansQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<BudgetPlanDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_budget_plans(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListBudgetPlansQuery>,
) -> Result<ApiResponse<Vec<BudgetPlanDto>>, AppError> {
    assert_permissions(&user, &["finance-budgets.read"])?;
    let plans = use_cases::list::execute(&state, query).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(plans)).await)
}

#[utoipa::path(
    get,
    path = "/finance-budgets/{id}",
    tag = "Finance Budgets",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<BudgetPlanDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_budget_plan(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<BudgetPlanDto>, AppError> {
    assert_permissions(&user, &["finance-budgets.read"])?;
    let plan = use_cases::get::execute(&state, id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(plan)).await)
}

#[utoipa::path(
    post,
    path = "/finance-budgets",
    tag = "Finance Budgets",
    request_body = CreateBudgetPlanRequest,
    responses(
        (status = 201, body = ApiResponse<BudgetPlanDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_budget_plan(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<CreateBudgetPlanRequest>,
) -> Result<ApiResponse<BudgetPlanDto>, AppError> {
    assert_permissions(&user, &["finance-budgets.manage"])?;
    let actor_id = user.user_uuid()?;
    let created = use_cases::create::execute(&state, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::created(created)).await)
}

#[utoipa::path(
    patch,
    path = "/finance-budgets/{id}",
    tag = "Finance Budgets",
    params(("id" = Uuid, Path)),
    request_body = UpdateBudgetPlanRequest,
    responses(
        (status = 200, body = ApiResponse<BudgetPlanDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_budget_plan(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateBudgetPlanRequest>,
) -> Result<ApiResponse<BudgetPlanDto>, AppError> {
    assert_permissions(&user, &["finance-budgets.manage"])?;
    let actor_id = user.user_uuid()?;
    let updated = use_cases::update::execute(&state, id, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(updated)).await)
}

#[utoipa::path(
    post,
    path = "/finance-budgets/{id}/approve",
    tag = "Finance Budgets",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<BudgetPlanDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_approve_budget_plan(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<BudgetPlanDto>, AppError> {
    assert_permissions(&user, &["finance-budgets.approve"])?;
    let actor_id = user.user_uuid()?;
    let approved = use_cases::approve::execute(&state, id, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(approved)).await)
}

#[utoipa::path(
    post,
    path = "/finance-budgets/{id}/revise",
    tag = "Finance Budgets",
    params(("id" = Uuid, Path)),
    responses(
        (status = 201, body = ApiResponse<BudgetPlanDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_revise_budget_plan(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<BudgetPlanDto>, AppError> {
    assert_permissions(&user, &["finance-budgets.manage"])?;
    let actor_id = user.user_uuid()?;
    let revised = use_cases::revise::execute(&state, id, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::created(revised)).await)
}
