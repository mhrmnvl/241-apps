use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::super::domain::{AgendaAdminDto, AgendaVersionInput, PublishAgendaInput};
use super::super::use_cases::lifecycle;
use crate::state::PortalState;

#[utoipa::path(
    post,
    path = "/portal/agenda/{id}/publish",
    tag = "Portal Agenda",
    params(("id" = Uuid, Path)),
    request_body = PublishAgendaInput,
    responses(
        (status = 200, body = ApiResponse<AgendaAdminDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_publish_agenda(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<PublishAgendaInput>,
) -> Result<ApiResponse<AgendaAdminDto>, AppError> {
    assert_permissions(&user, &["portal-agendas.publish"])?;
    Ok(ApiResponse::ok(
        lifecycle::publish_agenda(&state, id, input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/agenda/{id}/unpublish",
    tag = "Portal Agenda",
    params(("id" = Uuid, Path)),
    request_body = AgendaVersionInput,
    responses(
        (status = 200, body = ApiResponse<AgendaAdminDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_unpublish_agenda(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<AgendaVersionInput>,
) -> Result<ApiResponse<AgendaAdminDto>, AppError> {
    assert_permissions(&user, &["portal-agendas.publish"])?;
    Ok(ApiResponse::ok(
        lifecycle::unpublish_agenda(&state, id, input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/agenda/{id}/archive",
    tag = "Portal Agenda",
    params(("id" = Uuid, Path)),
    request_body = AgendaVersionInput,
    responses(
        (status = 200, body = ApiResponse<AgendaAdminDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_archive_agenda(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<AgendaVersionInput>,
) -> Result<ApiResponse<AgendaAdminDto>, AppError> {
    assert_permissions(&user, &["portal-agendas.publish"])?;
    Ok(ApiResponse::ok(
        lifecycle::archive_agenda(&state, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/portal/agenda/{id}",
    tag = "Portal Agenda",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Agenda berhasil dihapus"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_agenda(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["portal-agendas.delete"])?;
    lifecycle::delete_agenda(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/portal/agenda/{id}/restore",
    tag = "Portal Agenda",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<AgendaAdminDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_restore_agenda(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<AgendaAdminDto>, AppError> {
    assert_permissions(&user, &["portal-agendas.delete"])?;
    Ok(ApiResponse::ok(
        lifecycle::restore_agenda(&state, id).await?,
    ))
}
