use platform_core::error::AppError;
use platform_core::storage::delete_or_log;
use serde_json::json;
use uuid::Uuid;

use crate::modules::downloads::repo;
use crate::shared::audit::record_audit;
use crate::state::AdmissionState;

pub(in crate::modules::downloads) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    id: Uuid,
) -> Result<(), AppError> {
    let removed = repo::writer::delete_download(&state.pool, id).await?;
    delete_or_log(
        state.storage.as_ref(),
        &removed.file_key,
        "removed download",
    )
    .await;

    let actor_str = actor_id.to_string();
    let res_id = removed.id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor_str),
        "admission.download.delete",
        "admission_downloads",
        Some(&res_id),
        Some(json!({ "title": removed.title })),
    )
    .await;
    Ok(())
}
