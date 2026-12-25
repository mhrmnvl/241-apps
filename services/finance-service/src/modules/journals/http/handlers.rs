use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::journals::dto::{
    JournalEntryDto, ListJournalsQuery, PostManualJournalRequest, PostOpeningBalanceRequest,
    ReverseJournalRequest,
};
use crate::modules::journals::use_cases;
use crate::state::FinanceState;

#[utoipa::path(
    get,
    path = "/finance-journals",
    tag = "Finance Journals",
    params(ListJournalsQuery),
    responses(
        (status = 200, body = PaginatedResponse<JournalEntryDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_journals(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListJournalsQuery>,
) -> Result<PaginatedResponse<JournalEntryDto>, AppError> {
    assert_permissions(&user, &["finance-journals.read"])?;
    let page = use_cases::list::execute(&state, query).await?;
    Ok(with_actor_names(&state, page).await)
}

#[utoipa::path(
    get,
    path = "/finance-journals/{id}",
    tag = "Finance Journals",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<JournalEntryDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_journal(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<JournalEntryDto>, AppError> {
    assert_permissions(&user, &["finance-journals.read"])?;
    let entry = use_cases::get::execute(&state, id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(entry)).await)
}

#[utoipa::path(
    post,
    path = "/finance-journals",
    tag = "Finance Journals",
    request_body = PostManualJournalRequest,
    responses(
        (status = 201, body = ApiResponse<JournalEntryDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_post_manual_journal(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<PostManualJournalRequest>,
) -> Result<ApiResponse<JournalEntryDto>, AppError> {
    assert_permissions(&user, &["finance-journals.manage"])?;
    let actor_id = user.user_uuid()?;
    let posted = use_cases::post_manual::execute(&state, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::created(posted)).await)
}

#[utoipa::path(
    post,
    path = "/finance-journals/opening-balance",
    tag = "Finance Journals",
    request_body = PostOpeningBalanceRequest,
    responses(
        (status = 201, body = ApiResponse<JournalEntryDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_post_opening_balance(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Json(body): Json<PostOpeningBalanceRequest>,
) -> Result<ApiResponse<JournalEntryDto>, AppError> {
    assert_permissions(&user, &["finance-journals.manage"])?;
    let actor_id = user.user_uuid()?;
    let posted = use_cases::post_opening_balance::execute(&state, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::created(posted)).await)
}

#[utoipa::path(
    post,
    path = "/finance-journals/{id}/reverse",
    tag = "Finance Journals",
    params(("id" = Uuid, Path)),
    request_body = ReverseJournalRequest,
    responses(
        (status = 200, body = ApiResponse<JournalEntryDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_reverse_journal(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
    Json(body): Json<ReverseJournalRequest>,
) -> Result<ApiResponse<JournalEntryDto>, AppError> {
    assert_permissions(&user, &["finance-journals.manage"])?;
    let actor_id = user.user_uuid()?;
    let reversal = use_cases::reverse::execute(&state, id, body, actor_id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(reversal)).await)
}
