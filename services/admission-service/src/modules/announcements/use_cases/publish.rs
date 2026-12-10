use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::announcements::dto::AnnouncementDto;
use crate::modules::announcements::repo;
use crate::modules::notifications;
use crate::shared::audit::record_audit;
use crate::state::AdmissionState;

pub(in crate::modules::announcements) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    id: Uuid,
) -> Result<AnnouncementDto, AppError> {
    let mut tx = state.pool.begin().await?;
    let updated = repo::writer::publish_announcement_in_tx(&mut tx, id).await?;
    notifications::notify_scope_in_tx(&mut tx, updated.wave_id, &updated.title, &updated.content)
        .await?;
    tx.commit().await?;

    let actor_str = actor_id.to_string();
    let res_id = updated.id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor_str),
        "admission.announcement.publish",
        "admission_announcements",
        Some(&res_id),
        Some(json!({ "waveId": updated.wave_id, "title": updated.title })),
    )
    .await;
    Ok(AnnouncementDto::from(updated))
}
