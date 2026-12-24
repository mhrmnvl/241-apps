mod domain;
pub(crate) mod dto;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AdmissionState;

pub(crate) use dto::BankAccountRefDto;
pub(crate) use http::BankAccountsApi;
pub(crate) use repo::{find_active_bank_account, list_active_bank_accounts};

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}
