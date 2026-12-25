use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::announcements::repo;
use crate::state::AdmissionState;
use platform_core::audit_log::audit;

pub(in crate::modules::announcements) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    id: Uuid,
) -> Result<(), AppError> {
    let existing = repo::reader::find_active_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("ANNOUNCEMENT_NOT_FOUND"))?;
    repo::writer::soft_delete_announcement(&state.pool, id).await?;

    let actor_str = actor_id.to_string();
    let res_id = existing.id.to_string();
    audit(
        state.audit_log.as_ref(),
        Some(actor_str),
        "admission-announcements.delete",
        Some(res_id),
        Some(json!({ "title": existing.title })),
    )
    .await;
    Ok(())
}
