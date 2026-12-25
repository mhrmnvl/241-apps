use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::waves::repo;
use crate::state::AdmissionState;
use platform_core::audit_log::audit;

pub(in crate::modules::waves) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    id: Uuid,
) -> Result<(), AppError> {
    let deleted = repo::writer::soft_delete_wave(&state.pool, id).await?;

    let actor_str = actor_id.to_string();
    let res_id = deleted.id.to_string();
    audit(
        state.audit_log.as_ref(),
        Some(actor_str),
        "admission-waves.delete",
        Some(res_id),
        Some(json!({ "code": deleted.code })),
    )
    .await;
    Ok(())
}
