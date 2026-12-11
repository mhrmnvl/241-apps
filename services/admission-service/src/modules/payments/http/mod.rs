mod handlers;

use axum::Router;
use axum::routing::{get, patch, post};
use utoipa::OpenApi;

use crate::modules::bank_accounts::BankAccountRefDto;
use crate::modules::payments::domain::dto::{
    AddPaymentForm, CancelPaymentRequest, EligibleApplicationDto, PaymentDecisionDto,
    PaymentQueueCountsDto, PaymentQueueMetaDto, PaymentQueueProofFileDto, PaymentQueueRowDto,
    PaymentQueueStatus, VerifyPaymentRequest, VerifyPaymentStatus,
};
use crate::state::AdmissionState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::handle_get_queue,
        handlers::handle_get_eligible,
        handlers::handle_add_payment,
        handlers::handle_verify_payment,
        handlers::handle_cancel_payment
    ),
    components(schemas(
        PaymentQueueStatus,
        VerifyPaymentStatus,
        VerifyPaymentRequest,
        CancelPaymentRequest,
        AddPaymentForm,
        PaymentQueueCountsDto,
        PaymentQueueMetaDto,
        PaymentQueueProofFileDto,
        PaymentQueueRowDto,
        EligibleApplicationDto,
        PaymentDecisionDto,
        BankAccountRefDto
    ))
)]
pub(crate) struct PaymentsApi;

pub(super) fn router() -> Router<AdmissionState> {
    Router::new()
        .route("/admissions/payments", get(handlers::handle_get_queue))
        .route(
            "/admissions/payments/eligible-applications",
            get(handlers::handle_get_eligible),
        )
        .route(
            "/admissions/payments/{applicationId}/verify",
            patch(handlers::handle_verify_payment),
        )
        .route(
            "/admissions/payments/{applicationId}/cancel",
            post(handlers::handle_cancel_payment),
        )
}

pub(super) fn upload_router() -> Router<AdmissionState> {
    Router::new().route("/admissions/payments", post(handlers::handle_add_payment))
}
