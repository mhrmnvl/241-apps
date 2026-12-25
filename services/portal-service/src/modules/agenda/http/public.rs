use axum::extract::{Path, Query, State};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};

use super::super::domain::{AgendaSummaryDto, PublicAgendaListQuery};
use super::super::use_cases::public_reads;
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/public/agenda",
    tag = "Portal Public Agenda",
    params(PublicAgendaListQuery),
    security(()),
    responses(
        (status = 200, body = PaginatedResponse<AgendaSummaryDto>)
    )
)]
pub(crate) async fn handle_list_public_agendas(
    State(state): State<PortalState>,
    Query(query): Query<PublicAgendaListQuery>,
) -> Result<PaginatedResponse<AgendaSummaryDto>, AppError> {
    public_reads::list_public_agendas(&state, query).await
}

#[utoipa::path(
    get,
    path = "/portal/public/agenda/{slug}",
    tag = "Portal Public Agenda",
    params(("slug" = String, Path)),
    security(()),
    responses(
        (status = 200, body = ApiResponse<AgendaSummaryDto>),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_public_agenda(
    State(state): State<PortalState>,
    Path(slug): Path<String>,
) -> Result<ApiResponse<AgendaSummaryDto>, AppError> {
    Ok(ApiResponse::ok(
        public_reads::get_public_agenda(&state, &slug).await?,
    ))
}
