mod domain;
mod html_builder;
mod http;
mod repo;
mod static_pages;
mod use_cases;

use axum::Router;

use crate::state::PortalState;

pub(crate) use http::HomepageApi;

pub(crate) fn router() -> Router<PortalState> {
    http::router()
}

pub(crate) fn crawler_router() -> Router<PortalState> {
    http::crawler_router()
}
