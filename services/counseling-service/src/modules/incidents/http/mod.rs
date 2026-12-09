pub(crate) mod dto;
pub(crate) mod handlers;

use axum::Router;
use axum::routing::{delete, get, post};

use crate::modules::incidents::http::handlers::{
    handle_create_incident, handle_delete_incident, handle_delete_incident_evidence,
    handle_get_incident, handle_list_incidents, handle_update_incident,
    handle_upload_incident_evidence,
};
use crate::state::CounselingState;

pub(crate) fn router() -> Router<CounselingState> {
    Router::new()
        .route(
            "/counseling-incidents",
            get(handle_list_incidents).post(handle_create_incident),
        )
        .route(
            "/counseling-incidents/{id}",
            get(handle_get_incident)
                .patch(handle_update_incident)
                .delete(handle_delete_incident),
        )
        .route(
            "/counseling-incidents/{id}/evidences/{evidenceId}",
            delete(handle_delete_incident_evidence),
        )
}

pub(crate) fn upload_router() -> Router<CounselingState> {
    Router::new().route(
        "/counseling-incidents/{id}/evidences",
        post(handle_upload_incident_evidence),
    )
}
