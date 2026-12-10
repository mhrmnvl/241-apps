pub mod domain;
pub mod dto;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

pub use domain::{
    CreatePaymentInTxInput, PayerPaymentSummary, PaymentAllocationInput, PaymentAllocationRow,
    PaymentProofFileRow, PaymentRow,
};
pub use repo::{get_payer_payment_summary, list_payments_for_payer};
pub use use_cases::create::create_payment_in_tx;
pub(crate) use use_cases::list::execute as list_payments;
pub use use_cases::receipt::execute as get_payment_receipt;

use crate::state::FinanceState;

pub(crate) fn router() -> Router<FinanceState> {
    http::router()
}

pub(crate) fn upload_router() -> Router<FinanceState> {
    http::upload_router()
}
