use jiff::Timestamp;
use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::incoming::domain::resolve_completed_at;
use crate::modules::me_dispositions::domain::{MyDisposition, UpdateMyDispositionInput};
use crate::modules::me_dispositions::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    id: Uuid,
    input: UpdateMyDispositionInput,
) -> Result<MyDisposition, AppError> {
    let assignee_user_id = user.user_uuid()?;
    let completion_note = input.completion_note.normalize();
    let mut tx = state.pool.begin().await?;
    let (existing_status, existing_completed_at) =
        repo::lock_mine_state_for_update(&mut tx, id, assignee_user_id)
            .await?
            .ok_or_else(|| AppError::not_found("Disposisi tidak ditemukan"))?;
    let next_status = input.status.unwrap_or(existing_status);
    let next_completed_at =
        resolve_completed_at(existing_completed_at, next_status, Timestamp::now());
    let updated = repo::update_mine_in_tx(
        &mut tx,
        id,
        assignee_user_id,
        next_status,
        &completion_note,
        next_completed_at,
    )
    .await?;
    tx.commit().await?;
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(user.user_id.clone()),
            action: "correspondence-dispositions.update-own".to_owned(),
            resource: "letter_disposition".to_owned(),
            resource_id: Some(updated.id.to_string()),
            metadata: Some(json!({
                "incomingLetterId": updated.incoming_letter_id,
                "status": updated.status,
            })),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
    Ok(updated)
}
