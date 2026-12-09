pub(crate) mod case_handlers;
pub(crate) mod dto;
pub(crate) mod session_handlers;

use axum::Router;
use axum::routing::{get, put};

use crate::modules::cases::http::case_handlers::{
    handle_create_case, handle_delete_case, handle_get_case, handle_list_cases,
    handle_sync_case_incidents, handle_update_case,
};
use crate::modules::cases::http::session_handlers::{
    handle_create_case_session, handle_delete_case_session, handle_list_case_sessions,
    handle_update_case_session,
};
use crate::state::CounselingState;

pub(crate) fn router() -> Router<CounselingState> {
    Router::new()
        .route(
            "/counseling-cases",
            get(handle_list_cases).post(handle_create_case),
        )
        .route(
            "/counseling-cases/{id}",
            get(handle_get_case)
                .patch(handle_update_case)
                .delete(handle_delete_case),
        )
        .route(
            "/counseling-cases/{id}/incidents",
            put(handle_sync_case_incidents),
        )
        .route(
            "/counseling-cases/{id}/sessions",
            get(handle_list_case_sessions).post(handle_create_case_session),
        )
        .route(
            "/counseling-cases/{id}/sessions/{sessionId}",
            axum::routing::patch(handle_update_case_session).delete(handle_delete_case_session),
        )
}
