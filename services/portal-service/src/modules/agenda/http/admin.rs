use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::super::domain::{
    AdminAgendaListQuery, AgendaAdminDto, CreateAgendaInput, UpdateAgendaInput,
};
use super::super::use_cases::admin;
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/agenda",
    tag = "Portal Agenda",
    params(AdminAgendaListQuery),
    responses(
        (status = 200, body = PaginatedResponse<AgendaAdminDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_agendas(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Query(query): Query<AdminAgendaListQuery>,
) -> Result<PaginatedResponse<AgendaAdminDto>, AppError> {
    assert_permissions(&user, &["portal-agendas.read"])?;
    admin::list_admin_agendas(&state, query).await
}

#[utoipa::path(
    get,
    path = "/portal/agenda/{id}",
    tag = "Portal Agenda",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<AgendaAdminDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_agenda(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<AgendaAdminDto>, AppError> {
    assert_permissions(&user, &["portal-agendas.read"])?;
    Ok(ApiResponse::ok(admin::get_admin_agenda(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/portal/agenda",
    tag = "Portal Agenda",
    request_body = CreateAgendaInput,
    responses(
        (status = 201, body = ApiResponse<AgendaAdminDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_agenda(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Json(input): Json<CreateAgendaInput>,
) -> Result<ApiResponse<AgendaAdminDto>, AppError> {
    assert_permissions(&user, &["portal-agendas.create"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        admin::create_agenda(&state, actor_id, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/portal/agenda/{id}",
    tag = "Portal Agenda",
    params(("id" = Uuid, Path)),
    request_body = UpdateAgendaInput,
    responses(
        (status = 200, body = ApiResponse<AgendaAdminDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_agenda(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateAgendaInput>,
) -> Result<ApiResponse<AgendaAdminDto>, AppError> {
    assert_permissions(&user, &["portal-agendas.update"])?;
    Ok(ApiResponse::ok(
        admin::update_agenda(&state, id, input).await?,
    ))
}
