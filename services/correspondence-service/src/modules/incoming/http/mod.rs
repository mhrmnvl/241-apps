pub(crate) mod disposition_handlers;
pub(crate) mod file_handlers;
pub(crate) mod letter_handlers;

use axum::Router;
use axum::routing::{get, patch, post};

use crate::modules::incoming::http::disposition_handlers::{
    handle_create_disposition, handle_delete_disposition, handle_update_disposition,
};
use crate::modules::incoming::http::file_handlers::{
    handle_download_incoming_file, handle_upload_incoming_file,
};
use crate::modules::incoming::http::letter_handlers::{
    handle_create_incoming_letter, handle_delete_incoming_letter, handle_get_incoming_letter,
    handle_list_incoming_letters, handle_update_incoming_letter,
};
use crate::state::CorrespondenceState;

pub use file_handlers::UploadIncomingFileForm;

pub(crate) fn router() -> Router<CorrespondenceState> {
    Router::new()
        .route(
            "/correspondence/incoming-letters",
            get(handle_list_incoming_letters).post(handle_create_incoming_letter),
        )
        .route(
            "/correspondence/incoming-letters/{id}",
            get(handle_get_incoming_letter)
                .patch(handle_update_incoming_letter)
                .delete(handle_delete_incoming_letter),
        )
        .route(
            "/correspondence/incoming-letters/{id}/file",
            get(handle_download_incoming_file),
        )
        .route(
            "/correspondence/incoming-letters/{id}/dispositions",
            post(handle_create_disposition),
        )
        .route(
            "/correspondence/dispositions/{id}",
            patch(handle_update_disposition).delete(handle_delete_disposition),
        )
}

pub(crate) fn upload_router() -> Router<CorrespondenceState> {
    Router::new().route(
        "/correspondence/incoming-letters/{id}/file",
        post(handle_upload_incoming_file),
    )
}
