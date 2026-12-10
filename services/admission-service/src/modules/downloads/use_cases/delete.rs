use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::best_effort_delete;
use crate::modules::downloads::repo;
use crate::shared::audit::record_audit;
use crate::state::AdmissionState;

pub(in crate::modules::downloads) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    id: Uuid,
) -> Result<(), AppError> {
    let removed = repo::writer::delete_download(&state.pool, id).await?;
    best_effort_delete(state, &removed.file_key).await;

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
