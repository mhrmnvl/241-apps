use serde_json::json;
use service_kit::error::AppError;
use service_kit::storage::delete_or_log;
use uuid::Uuid;

use crate::modules::downloads::repo;
use crate::state::AdmissionState;
use service_kit::audit_log::audit;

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
    audit(
        state.audit_log.as_ref(),
        Some(actor_str),
        "admission-downloads.delete",
        Some(res_id),
        Some(json!({ "title": removed.title })),
    )
    .await;
    Ok(())
}
