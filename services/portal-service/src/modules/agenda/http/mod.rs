mod admin;
mod lifecycle;
mod public;

use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;

use super::domain::{
    AgendaAdminDto, AgendaScope, AgendaSummaryDto, AgendaVersionInput, CreateAgendaInput,
    PublishAgendaInput, UpdateAgendaInput,
};
use crate::shared::visibility::ContentStatus;
use crate::state::PortalState;

#[derive(OpenApi)]
#[openapi(
    paths(
        admin::handle_list_agendas,
        admin::handle_get_agenda,
        admin::handle_create_agenda,
        admin::handle_update_agenda,
        lifecycle::handle_publish_agenda,
        lifecycle::handle_unpublish_agenda,
        lifecycle::handle_archive_agenda,
        lifecycle::handle_delete_agenda,
        lifecycle::handle_restore_agenda,
        public::handle_list_public_agendas,
        public::handle_get_public_agenda,
    ),
    components(schemas(
        AgendaScope,
        AgendaSummaryDto,
        AgendaAdminDto,
        CreateAgendaInput,
        UpdateAgendaInput,
        PublishAgendaInput,
        AgendaVersionInput,
        ContentStatus,
    ))
)]
pub(crate) struct AgendaApi;

pub(crate) fn router() -> Router<PortalState> {
    Router::new()
        .route(
            "/portal/agenda",
            get(admin::handle_list_agendas).post(admin::handle_create_agenda),
        )
        .route(
            "/portal/agenda/{id}",
            get(admin::handle_get_agenda)
                .patch(admin::handle_update_agenda)
                .delete(lifecycle::handle_delete_agenda),
        )
        .route(
            "/portal/agenda/{id}/publish",
            post(lifecycle::handle_publish_agenda),
        )
        .route(
            "/portal/agenda/{id}/unpublish",
            post(lifecycle::handle_unpublish_agenda),
        )
        .route(
            "/portal/agenda/{id}/archive",
            post(lifecycle::handle_archive_agenda),
        )
        .route(
            "/portal/agenda/{id}/restore",
            post(lifecycle::handle_restore_agenda),
        )
        .route(
            "/portal/public/agenda",
            get(public::handle_list_public_agendas),
        )
        .route(
            "/portal/public/agenda/{slug}",
            get(public::handle_get_public_agenda),
        )
}
