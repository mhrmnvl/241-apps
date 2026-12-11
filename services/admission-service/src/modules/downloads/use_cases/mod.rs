pub(super) mod create;
pub(super) mod delete;
pub(super) mod get_file;
pub(super) mod list;
pub(super) mod reorder;
pub(super) mod update;

use crate::state::AdmissionState;

pub(super) async fn best_effort_delete(state: &AdmissionState, file_key: &str) {
    if let Err(err) = state.storage.delete(file_key).await {
        tracing::warn!(
            file_key = %file_key,
            error = %err,
            "failed to remove download object from storage"
        );
    }
}
