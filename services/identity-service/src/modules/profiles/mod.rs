pub mod address_policy;
pub mod domain;
pub mod http;
pub mod repo;
pub mod use_cases;

use axum::Router;

use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    http::router()
}
