mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AdmissionState;

pub use domain::dto::{
    InternalPaymentDto, PaymentDecisionDto, VerifyPaymentInput, VerifyPaymentRequest,
    VerifyPaymentStatus,
};
pub(crate) use http::PaymentsApi;
pub use repo::queue::find_internal_payments;
pub use use_cases::verify::verify_payment;

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}

pub(crate) fn upload_router() -> Router<AdmissionState> {
    http::upload_router()
}
