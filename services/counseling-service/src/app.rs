use axum::Router;
use axum::extract::DefaultBodyLimit;
use platform_core::health::health_router;
use platform_core::middleware::{
    DEFAULT_BODY_LIMIT_BYTES, apply_standard_layers_without_body_limit, body_limit_layer,
};

use crate::modules::{
    activities, attachments, cases, dashboard, ethics, gate_passes, incidents, letters, references,
};
use crate::state::CounselingState;

const MAX_UPLOAD_BODY_BYTES: usize = 11 * 1024 * 1024;
const MAX_IMAGE_ASSET_BODY_BYTES: usize = 3 * 1024 * 1024;

pub fn build_router(state: CounselingState) -> Router {
    let health = health_router(state.pool.clone());
    let json_routes = Router::new()
        .merge(activities::router())
        .merge(attachments::router())
        .merge(cases::router())
        .merge(dashboard::router())
        .merge(ethics::router())
        .merge(gate_passes::router())
        .merge(incidents::router())
        .merge(letters::router())
        .merge(references::router())
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES));
    let upload_routes = activities::upload_router()
        .merge(incidents::upload_router())
        .merge(letters::upload_router())
        .layer(DefaultBodyLimit::max(MAX_UPLOAD_BODY_BYTES))
        .layer(body_limit_layer(MAX_UPLOAD_BODY_BYTES));
    let image_upload_routes = letters::image_upload_router()
        .layer(DefaultBodyLimit::max(MAX_IMAGE_ASSET_BODY_BYTES))
        .layer(body_limit_layer(MAX_IMAGE_ASSET_BODY_BYTES));
    let router = json_routes
        .merge(upload_routes)
        .merge(image_upload_routes)
        .with_state(state)
        .merge(health);
    apply_standard_layers_without_body_limit(router)
}
