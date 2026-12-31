use std::sync::Arc;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use service_kit::change_log::with_change_log;
use service_kit::health::health_router;
use service_kit::middleware::{
    DEFAULT_BODY_LIMIT_BYTES, apply_standard_layers_without_body_limit, body_limit_layer,
    with_upload_limits,
};

use crate::modules::{
    agenda, employee_messages, files, gallery, homepage, media, other_apps, pages, posts,
    prayer_calendar, school_profile, stories, taxonomy, works,
};
use crate::shared::upload::MAX_UPLOAD_BODY_BYTES;
use crate::state::PortalState;

pub fn apply_json_body_limit<S>(router: Router<S>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router
        .layer(DefaultBodyLimit::max(DEFAULT_BODY_LIMIT_BYTES))
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES))
}

pub fn build_router_with_routes(
    state: PortalState,
    json_routes: Router<PortalState>,
    upload_routes: Router<PortalState>,
) -> Router {
    let audit_log = Arc::clone(&state.audit_log);
    let health =
        health_router(state.pool.clone()).layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES));
    let json = apply_json_body_limit(json_routes);
    let uploads = with_upload_limits(upload_routes, MAX_UPLOAD_BODY_BYTES);
    let crawler = apply_json_body_limit(homepage::crawler_router());
    let router = json
        .merge(uploads)
        .merge(crawler)
        .with_state(state)
        .merge(health);
    apply_standard_layers_without_body_limit(with_change_log(router, audit_log))
}

pub fn build_router(state: PortalState) -> Router {
    let json_routes = Router::new()
        .merge(files::router())
        .merge(media::router())
        .merge(posts::router())
        .merge(taxonomy::router())
        .merge(gallery::router())
        .merge(agenda::router())
        .merge(pages::router())
        .merge(school_profile::router())
        .merge(prayer_calendar::router())
        .merge(homepage::router())
        .merge(employee_messages::router())
        .merge(stories::router())
        .merge(works::router())
        .merge(other_apps::router());
    let upload_routes = Router::new()
        .merge(files::upload_router())
        .merge(school_profile::upload_router());
    build_router_with_routes(state, json_routes, upload_routes)
}
