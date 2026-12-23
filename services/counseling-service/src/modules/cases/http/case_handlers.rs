use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::{PaginationParams, SortOrder};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::cases::domain::{CreateCaseInput, SyncCaseIncidentsInput, UpdateCaseInput};
use crate::modules::cases::http::dto::ListCasesQuery;
use crate::modules::cases::use_cases::list::ListCasesFilter;
use crate::modules::cases::use_cases::{
    CaseDetailDto, CaseDto, create, delete, get, list, sync_incidents, update,
};
use crate::state::CounselingState;

#[utoipa::path(
    get,
    path = "/counseling-cases",
    tag = "Counseling Cases",
    params(ListCasesQuery),
    responses(
        (status = 200, body = PaginatedResponse<CaseDto>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_cases(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Query(query): Query<ListCasesQuery>,
) -> Result<PaginatedResponse<CaseDto>, AppError> {
    assert_permissions(&user, &["counseling-cases.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListCasesFilter {
        student_id: query.student_id,
        category: query.category,
        status: query.status,
        assigned_counselor_user_id: query.assigned_counselor_user_id,
        semester_id: query.semester_id,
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
    path = "/counseling-cases/{id}",
    tag = "Counseling Cases",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<CaseDetailDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_case(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<CaseDetailDto>, AppError> {
    assert_permissions(&user, &["counseling-cases.read"])?;
    Ok(ApiResponse::ok(get::execute(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/counseling-cases",
    tag = "Counseling Cases",
    request_body = CreateCaseInput,
    responses(
        (status = 201, body = ApiResponse<CaseDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_case(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Json(input): Json<CreateCaseInput>,
) -> Result<ApiResponse<CaseDetailDto>, AppError> {
    assert_permissions(&user, &["counseling-cases.create"])?;
    let actor_uuid = user.user_uuid()?;
    let created = create::execute(&state, &user.user_id, actor_uuid, input).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/counseling-cases/{id}",
    tag = "Counseling Cases",
    params(("id" = Uuid, Path)),
    request_body = UpdateCaseInput,
    responses(
        (status = 200, body = ApiResponse<CaseDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_case(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateCaseInput>,
) -> Result<ApiResponse<CaseDetailDto>, AppError> {
    assert_permissions(&user, &["counseling-cases.update"])?;
    let actor_uuid = user.user_uuid()?;
    let updated = update::execute(&state, &user.user_id, actor_uuid, id, input).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/counseling-cases/{id}",
    tag = "Counseling Cases",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<bool>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_case(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<bool>, AppError> {
    assert_permissions(&user, &["counseling-cases.delete"])?;
    let actor_uuid = user.user_uuid()?;
    delete::execute(&state, &user.user_id, actor_uuid, id).await?;
    Ok(ApiResponse::ok(true))
}

#[utoipa::path(
    put,
    path = "/counseling-cases/{id}/incidents",
    tag = "Counseling Cases",
    params(("id" = Uuid, Path)),
    request_body = SyncCaseIncidentsInput,
    responses(
        (status = 200, body = ApiResponse<CaseDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_sync_case_incidents(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
    Json(input): Json<SyncCaseIncidentsInput>,
) -> Result<ApiResponse<CaseDetailDto>, AppError> {
    assert_permissions(&user, &["counseling-cases.update"])?;
    let synced = sync_incidents::execute(&state, &user.user_id, id, input).await?;
    Ok(ApiResponse::ok(synced))
}
