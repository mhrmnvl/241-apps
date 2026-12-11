pub mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::PortalState;

pub use domain::{
    MediaLibraryItemDto, MediaOwnerColumn, MediaUsageDto, MediaUsageOwnerDto, MediaUsageOwnerType,
    SyncMediaUsageCommand,
};
pub(crate) use http::MediaApi;
pub use use_cases::{find_file_references_tx, replace_usages_tx};

pub(crate) fn router() -> Router<PortalState> {
    http::router()
}
