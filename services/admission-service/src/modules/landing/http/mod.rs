mod admin;
mod public;

use axum::Router;
use axum::routing::{get, post, put};
use utoipa::OpenApi;

use crate::modules::landing::domain::LandingImagePurpose;
use crate::modules::landing::dto::{
    LandingDraftOverviewDto, LandingImageDto, LandingImageUploadForm, LandingPublishedDto,
    SaveLandingSectionRequest,
};
use crate::state::AdmissionState;

#[derive(OpenApi)]
#[openapi(
    paths(
        public::handle_get_published_landing,
        public::handle_stream_landing_image,
        admin::handle_get_landing_draft,
        admin::handle_save_landing_section,
        admin::handle_upload_landing_image,
        admin::handle_publish_landing,
        admin::handle_discard_landing
    ),
    components(schemas(
        LandingPublishedDto,
        LandingDraftOverviewDto,
        LandingImageDto,
        LandingImagePurpose,
        SaveLandingSectionRequest,
        LandingImageUploadForm
    ))
)]
pub(crate) struct LandingApi;

pub(super) fn router() -> Router<AdmissionState> {
    Router::new()
        .route(
            "/admissions/landing",
            get(public::handle_get_published_landing),
        )
        .route(
            "/admissions/landing/images/{id}",
            get(public::handle_stream_landing_image),
        )
        .route(
            "/admissions/landing/draft",
            get(admin::handle_get_landing_draft),
        )
        .route(
            "/admissions/landing/sections/{key}",
            put(admin::handle_save_landing_section),
        )
        .route(
            "/admissions/landing/publish",
            post(admin::handle_publish_landing),
        )
        .route(
            "/admissions/landing/discard",
            post(admin::handle_discard_landing),
        )
}

pub(super) fn upload_router() -> Router<AdmissionState> {
    Router::new().route(
        "/admissions/landing/images",
        post(admin::handle_upload_landing_image),
    )
}
