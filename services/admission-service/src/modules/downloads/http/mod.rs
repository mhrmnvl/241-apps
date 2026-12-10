mod admin;
mod public;

use axum::Router;
use axum::routing::{delete, get, patch, post, put};
use utoipa::OpenApi;

use crate::modules::downloads::dto::{
    ActiveDownloadDto, DownloadAdminDto, DownloadMultipartForm, ReorderDownloadsRequest,
};
use crate::state::AdmissionState;

#[derive(OpenApi)]
#[openapi(
    paths(
        public::handle_list_active_downloads,
        public::handle_stream_download_file,
        admin::handle_list_downloads,
        admin::handle_create_download,
        admin::handle_reorder_downloads,
        admin::handle_update_download,
        admin::handle_delete_download
    ),
    components(schemas(
        DownloadAdminDto,
        ActiveDownloadDto,
        ReorderDownloadsRequest,
        DownloadMultipartForm
    ))
)]
pub(crate) struct DownloadsApi;

pub(super) fn router() -> Router<AdmissionState> {
    Router::new()
        .route(
            "/admissions/downloads/active",
            get(public::handle_list_active_downloads),
        )
        .route(
            "/admissions/downloads/{id}/file",
            get(public::handle_stream_download_file),
        )
        .route("/admissions/downloads", get(admin::handle_list_downloads))
        .route(
            "/admissions/downloads/order",
            put(admin::handle_reorder_downloads),
        )
        .route(
            "/admissions/downloads/{id}",
            delete(admin::handle_delete_download),
        )
}

pub(super) fn upload_router() -> Router<AdmissionState> {
    Router::new()
        .route("/admissions/downloads", post(admin::handle_create_download))
        .route(
            "/admissions/downloads/{id}",
            patch(admin::handle_update_download),
        )
}
