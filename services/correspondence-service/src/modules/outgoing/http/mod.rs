pub(crate) mod file_handlers;
pub(crate) mod lifecycle_handlers;
pub(crate) mod read_handlers;
pub(crate) mod write_handlers;

use axum::Router;
use axum::routing::{get, post};

use crate::modules::outgoing::http::file_handlers::{
    handle_download_outgoing_archive, handle_download_snapshot_asset,
    handle_upload_outgoing_archive,
};
use crate::modules::outgoing::http::lifecycle_handlers::{
    handle_duplicate_outgoing_letter, handle_issue_outgoing_letter, handle_void_outgoing_letter,
};
use crate::modules::outgoing::http::read_handlers::{
    handle_get_outgoing_letter, handle_list_outgoing_letters,
};
use crate::modules::outgoing::http::write_handlers::{
    handle_create_outgoing_letter, handle_delete_outgoing_letter, handle_reserve_outgoing_letter,
    handle_update_outgoing_letter,
};
use crate::state::CorrespondenceState;

pub use file_handlers::UploadOutgoingArchiveForm;

pub(crate) fn router() -> Router<CorrespondenceState> {
    Router::new()
        .route(
            "/correspondence/outgoing-letters",
            get(handle_list_outgoing_letters).post(handle_create_outgoing_letter),
        )
        .route(
            "/correspondence/outgoing-letters/reserve",
            post(handle_reserve_outgoing_letter),
        )
        .route(
            "/correspondence/outgoing-letters/{id}",
            get(handle_get_outgoing_letter)
                .patch(handle_update_outgoing_letter)
                .delete(handle_delete_outgoing_letter),
        )
        .route(
            "/correspondence/outgoing-letters/{id}/issue",
            post(handle_issue_outgoing_letter),
        )
        .route(
            "/correspondence/outgoing-letters/{id}/void",
            post(handle_void_outgoing_letter),
        )
        .route(
            "/correspondence/outgoing-letters/{id}/duplicate",
            post(handle_duplicate_outgoing_letter),
        )
        .route(
            "/correspondence/outgoing-letters/{id}/archive-file",
            get(handle_download_outgoing_archive),
        )
        .route(
            "/correspondence/outgoing-letters/{id}/snapshot-asset/{slot}",
            get(handle_download_snapshot_asset),
        )
}

pub(crate) fn upload_router() -> Router<CorrespondenceState> {
    Router::new().route(
        "/correspondence/outgoing-letters/{id}/archive-file",
        post(handle_upload_outgoing_archive),
    )
}
