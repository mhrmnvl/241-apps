mod handlers;

use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;

use crate::modules::decisions::domain::{
    AcceptDecisionRequest, AcceptManyItemDto, AcceptManyOutcome, AcceptManyRequest,
    AcceptManyResponseDto, CancelDecisionRequest, DecisionCountsDto, DecisionMetaDto,
    DecisionOutcomeDto, DecisionRowDto, DecisionTab, RejectDecisionRequest,
};
use crate::state::AdmissionState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::handle_get_queue,
        handlers::handle_accept_many,
        handlers::handle_accept,
        handlers::handle_reject,
        handlers::handle_cancel_acceptance,
        handlers::handle_cancel_rejection
    ),
    components(schemas(
        DecisionTab,
        AcceptDecisionRequest,
        AcceptManyRequest,
        RejectDecisionRequest,
        CancelDecisionRequest,
        DecisionRowDto,
        DecisionCountsDto,
        DecisionMetaDto,
        DecisionOutcomeDto,
        AcceptManyOutcome,
        AcceptManyItemDto,
        AcceptManyResponseDto
    ))
)]
pub(crate) struct DecisionsApi;

pub(super) fn router() -> Router<AdmissionState> {
    Router::new()
        .route("/admissions/decisions", get(handlers::handle_get_queue))
        .route(
            "/admissions/decisions/{applicationId}/accept",
            post(handlers::handle_accept),
        )
        .route(
            "/admissions/decisions/{applicationId}/reject",
            post(handlers::handle_reject),
        )
        .route(
            "/admissions/decisions/{applicationId}/cancel-acceptance",
            post(handlers::handle_cancel_acceptance),
        )
        .route(
            "/admissions/decisions/{applicationId}/cancel-rejection",
            post(handlers::handle_cancel_rejection),
        )
}

pub(super) fn bulk_router() -> Router<AdmissionState> {
    Router::new().route(
        "/admissions/decisions/accept-many",
        post(handlers::handle_accept_many),
    )
}
