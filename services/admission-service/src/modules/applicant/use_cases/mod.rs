use crate::state::AdmissionState;

pub mod ensure;
pub mod form_options;
pub mod get_my;
pub mod grades;
pub mod late_due_dates;
pub mod register;
pub mod submit;
pub mod update;
pub mod update_addresses;
pub mod update_refs;
pub mod upload_attachment;
pub mod upload_doc;
pub mod upload_payment;

pub(super) async fn best_effort_delete_s3(state: &AdmissionState, key: &str) {
    if let Err(err) = state.storage.delete(key).await {
        tracing::warn!(storage_key = %key, error = %err, "failed to delete orphaned S3 object");
    }
}
