use axum::Router;
use axum::extract::DefaultBodyLimit;
use platform_core::health::health_router;
use platform_core::middleware::{
    DEFAULT_BODY_LIMIT_BYTES, apply_standard_layers_without_body_limit, body_limit_layer,
};

use crate::modules::{
    agenda, files, gallery, homepage, media, pages, posts, school_profile, taxonomy,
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

pub fn apply_upload_body_limit<S>(router: Router<S>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router
        .layer(DefaultBodyLimit::max(MAX_UPLOAD_BODY_BYTES))
        .layer(body_limit_layer(MAX_UPLOAD_BODY_BYTES))
}

pub fn build_router_with_routes(
    state: PortalState,
    json_routes: Router<PortalState>,
    upload_routes: Router<PortalState>,
) -> Router {
    let health =
        health_router(state.pool.clone()).layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES));
    let json = apply_json_body_limit(json_routes);
    let uploads = apply_upload_body_limit(upload_routes);
    let crawler = apply_json_body_limit(homepage::crawler_router());
    let router = json
        .merge(uploads)
        .merge(crawler)
        .with_state(state)
        .merge(health);
    apply_standard_layers_without_body_limit(router)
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
        .merge(homepage::router());
    let upload_routes = Router::new()
        .merge(files::upload_router())
        .merge(school_profile::upload_router());
    build_router_with_routes(state, json_routes, upload_routes)
}
