use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::announcements::repo;
use crate::shared::audit::record_audit;
use crate::state::AdmissionState;

pub(in crate::modules::announcements) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    id: Uuid,
) -> Result<(), AppError> {
    let existing = repo::reader::find_active_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Pengumuman tidak ditemukan"))?;
    repo::writer::soft_delete_announcement(&state.pool, id).await?;

    let actor_str = actor_id.to_string();
    let res_id = existing.id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor_str),
        "admission.announcement.delete",
        "admission_announcements",
        Some(&res_id),
        Some(json!({ "title": existing.title })),
    )
    .await;
    Ok(())
}
