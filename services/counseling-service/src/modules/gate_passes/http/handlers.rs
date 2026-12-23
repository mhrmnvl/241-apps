use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::{PaginationParams, SortOrder};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::gate_passes::domain::{CreateGatePassInput, UpdateGatePassInput};
use crate::modules::gate_passes::http::dto::ListGatePassesQuery;
use crate::modules::gate_passes::repo::ListGatePassesFilter;
use crate::modules::gate_passes::use_cases::{GatePassDto, create, delete, get, list, update};
use crate::state::CounselingState;

#[utoipa::path(
    get,
    path = "/counseling-gate-passes",
    tag = "Counseling Gate Passes",
    params(ListGatePassesQuery),
    responses(
        (status = 200, body = PaginatedResponse<GatePassDto>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_gate_passes(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Query(query): Query<ListGatePassesQuery>,
) -> Result<PaginatedResponse<GatePassDto>, AppError> {
    assert_permissions(&user, &["counseling-gate-passes.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListGatePassesFilter {
        student_id: query.student_id,
        classroom_id: query.classroom_id,
        semester_id: query.semester_id,
        pass_date: query.pass_date,
        date_from: query.date_from,
        date_to: query.date_to,
        direction: query.direction,
        status: query.status,
        search: query.search,
        sort_by: query.sort_by.unwrap_or_default(),
        sort_order: query.sort_order.unwrap_or(SortOrder::Desc),
    };
    let res = list::execute(&state, &filter, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/counseling-gate-passes/{id}",
    tag = "Counseling Gate Passes",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<GatePassDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_gate_pass(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<GatePassDto>, AppError> {
    assert_permissions(&user, &["counseling-gate-passes.read"])?;
    Ok(ApiResponse::ok(get::execute(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/counseling-gate-passes",
    tag = "Counseling Gate Passes",
    request_body = CreateGatePassInput,
    responses(
        (status = 201, body = ApiResponse<GatePassDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_gate_pass(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Json(input): Json<CreateGatePassInput>,
) -> Result<ApiResponse<GatePassDto>, AppError> {
    assert_permissions(&user, &["counseling-gate-passes.manage"])?;
    let actor_uuid = user.user_uuid()?;
    let created = create::execute(&state, &user.user_id, actor_uuid, input).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/counseling-gate-passes/{id}",
    tag = "Counseling Gate Passes",
    params(("id" = Uuid, Path)),
    request_body = UpdateGatePassInput,
    responses(
        (status = 200, body = ApiResponse<GatePassDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_gate_pass(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateGatePassInput>,
) -> Result<ApiResponse<GatePassDto>, AppError> {
    assert_permissions(&user, &["counseling-gate-passes.manage"])?;
    let updated = update::execute(&state, &user.user_id, id, input).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/counseling-gate-passes/{id}",
    tag = "Counseling Gate Passes",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<bool>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_gate_pass(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<bool>, AppError> {
    assert_permissions(&user, &["counseling-gate-passes.manage"])?;
    delete::execute(&state, &user.user_id, id).await?;
    Ok(ApiResponse::ok(true))
}
