use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::patch::PatchBody;
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde_json::json;
use uuid::Uuid;

use crate::modules::parents::domain::{
    CreateParentInput, ListParentsFilter, ParentDto, UpdateParentInput,
};
use crate::modules::parents::http::dto::ListParentsQuery;
use crate::modules::parents::use_cases::{create, delete, get, list, update};
use crate::shared::personal::may_read_personal;
use crate::state::StudentState;

#[utoipa::path(
    get,
    path = "/parents",
    tag = "Parents",
    params(ListParentsQuery),
    responses(
        (status = 200, body = PaginatedResponse<ParentDto>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_parents(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Query(query): Query<ListParentsQuery>,
) -> Result<PaginatedResponse<ParentDto>, AppError> {
    assert_permissions(&user, &["parents.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListParentsFilter {
        search: query.search,
        occupation_id: query.occupation_id,
        search_personal: may_read_personal(&user),
    };
    let result = list::execute(&state, &filter, page).await?;
    let items = result.items.into_iter().map(|item| item.for_reader(&user));
    Ok(PaginatedResponse::new(
        items.collect(),
        result.total,
        page.page,
        page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/parents/{id}",
    tag = "Parents",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ParentDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_parent(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ParentDto>, AppError> {
    assert_permissions(&user, &["parents.read"])?;
    Ok(ApiResponse::ok(
        get::execute(&state, id).await?.for_reader(&user),
    ))
}

#[utoipa::path(
    post,
    path = "/parents",
    tag = "Parents",
    request_body = CreateParentInput,
    responses(
        (status = 201, body = ApiResponse<ParentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_parent(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Json(input): Json<CreateParentInput>,
) -> Result<ApiResponse<ParentDto>, AppError> {
    assert_permissions(&user, &["parents.create"])?;
    let created = create::execute(&state, input).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id.clone()),
        "parents.create",
        Some(created.id.to_string()),
        None,
    )
    .await;
    Ok(ApiResponse::created(created.for_reader(&user)))
}

#[utoipa::path(
    patch,
    path = "/parents/{id}",
    tag = "Parents",
    params(("id" = Uuid, Path)),
    request_body = UpdateParentInput,
    responses(
        (status = 200, body = ApiResponse<ParentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_parent(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
    body: PatchBody<UpdateParentInput>,
) -> Result<ApiResponse<ParentDto>, AppError> {
    assert_permissions(&user, &["parents.update"])?;
    let updated = update::execute(&state, id, body.input).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id.clone()),
        "parents.update",
        Some(id.to_string()),
        Some(json!({ "fields": body.fields })),
    )
    .await;
    Ok(ApiResponse::ok(updated.for_reader(&user)))
}

#[utoipa::path(
    delete,
    path = "/parents/{id}",
    tag = "Parents",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Parent deleted"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_parent(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["parents.delete"])?;
    delete::execute(&state, id).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "parents.delete",
        Some(id.to_string()),
        None,
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
