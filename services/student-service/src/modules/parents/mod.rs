pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::StudentState;

pub use http::ParentsApi;
pub(crate) use repo::{
    find_or_insert_in_tx as find_or_insert_parent_in_tx, insert_in_tx as insert_parent_in_tx,
};

pub fn router() -> Router<StudentState> {
    http::router()
}
