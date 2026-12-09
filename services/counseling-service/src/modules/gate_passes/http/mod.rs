pub(crate) mod dto;
pub(crate) mod handlers;

use axum::Router;
use axum::routing::get;
use utoipa::OpenApi;

use crate::modules::gate_passes::domain::{
    CreateGatePassInput, GatePassDirection, GatePassReasonCategory, GatePassSortBy, GatePassStatus,
    UpdateGatePassInput,
};
use crate::modules::gate_passes::http::handlers::{
    handle_create_gate_pass, handle_delete_gate_pass, handle_get_gate_pass,
    handle_list_gate_passes, handle_update_gate_pass,
};
use crate::modules::gate_passes::use_cases::GatePassDto;
use crate::state::CounselingState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::handle_list_gate_passes,
        handlers::handle_get_gate_pass,
        handlers::handle_create_gate_pass,
        handlers::handle_update_gate_pass,
        handlers::handle_delete_gate_pass,
    ),
    components(schemas(
        GatePassDirection,
        GatePassReasonCategory,
        GatePassStatus,
        GatePassSortBy,
        GatePassDto,
        CreateGatePassInput,
        UpdateGatePassInput,
    ))
)]
pub(crate) struct GatePassesApi;

pub(crate) fn router() -> Router<CounselingState> {
    Router::new()
        .route(
            "/counseling-gate-passes",
            get(handle_list_gate_passes).post(handle_create_gate_pass),
        )
        .route(
            "/counseling-gate-passes/{id}",
            get(handle_get_gate_pass)
                .patch(handle_update_gate_pass)
                .delete(handle_delete_gate_pass),
        )
}
