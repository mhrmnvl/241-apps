pub(crate) mod attachments_http;
pub(crate) mod dto;
pub(crate) mod letters_http;
pub(crate) mod lifecycle_http;
pub(crate) mod multipart;
pub(crate) mod settings_http;
pub(crate) mod signers_http;

use axum::Router;
use axum::routing::{get, patch, post};

use crate::modules::letters::http::attachments_http::{
    handle_delete_letter_attachment, handle_link_letter_evidence, handle_update_letter_attachment,
    handle_upload_letter_attachment,
};
use crate::modules::letters::http::letters_http::{
    handle_create_letter, handle_delete_letter, handle_get_letter, handle_list_letters,
    handle_update_letter,
};
use crate::modules::letters::http::lifecycle_http::{
    handle_issue_letter, handle_upload_signed_archive, handle_void_letter,
};
use crate::modules::letters::http::settings_http::{
    handle_get_letter_counters, handle_get_letter_settings, handle_update_letter_counter,
    handle_update_letter_settings, handle_upload_letter_asset,
};
use crate::modules::letters::http::signers_http::{
    handle_create_signer, handle_delete_signer, handle_list_signers, handle_update_signer,
    handle_upload_signer_signature,
};
use crate::state::CounselingState;

pub(crate) fn router() -> Router<CounselingState> {
    Router::new()
        .route(
            "/counseling-letter-settings",
            get(handle_get_letter_settings).put(handle_update_letter_settings),
        )
        .route(
            "/counseling-letter-settings/counters",
            get(handle_get_letter_counters).put(handle_update_letter_counter),
        )
        .route(
            "/counseling-signers",
            get(handle_list_signers).post(handle_create_signer),
        )
        .route(
            "/counseling-signers/{id}",
            patch(handle_update_signer).delete(handle_delete_signer),
        )
        .route(
            "/counseling-letters",
            get(handle_list_letters).post(handle_create_letter),
        )
        .route(
            "/counseling-letters/{id}",
            get(handle_get_letter)
                .patch(handle_update_letter)
                .delete(handle_delete_letter),
        )
        .route("/counseling-letters/{id}/issue", post(handle_issue_letter))
        .route("/counseling-letters/{id}/void", post(handle_void_letter))
        .route(
            "/counseling-letters/{id}/attachments/link-evidence",
            post(handle_link_letter_evidence),
        )
        .route(
            "/counseling-letters/{id}/attachments/{entryId}",
            patch(handle_update_letter_attachment).delete(handle_delete_letter_attachment),
        )
}

pub(crate) fn upload_router() -> Router<CounselingState> {
    Router::new()
        .route(
            "/counseling-letters/{id}/attachments/upload",
            post(handle_upload_letter_attachment),
        )
        .route(
            "/counseling-letters/{id}/signed-archive",
            post(handle_upload_signed_archive),
        )
}

pub(crate) fn image_upload_router() -> Router<CounselingState> {
    Router::new()
        .route(
            "/counseling-letter-settings/assets/{kind}",
            post(handle_upload_letter_asset),
        )
        .route(
            "/counseling-signers/{id}/signature",
            post(handle_upload_signer_signature),
        )
}
