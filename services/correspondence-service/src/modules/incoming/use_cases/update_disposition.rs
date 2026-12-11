use jiff::Timestamp;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::incoming::domain::{
    DispositionDto, UpdateDispositionInput, resolve_completed_at, validate_update_disposition,
};
use crate::modules::incoming::repo;
use crate::modules::incoming::use_cases::write_disposition_audit;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    id: Uuid,
    input: UpdateDispositionInput,
) -> Result<DispositionDto, AppError> {
    let actor_id = user.user_uuid()?;
    let validated = validate_update_disposition(input)?;
    let mut tx = state.pool.begin().await?;
    let existing = repo::lock_active_disposition_for_update(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Disposisi tidak ditemukan"))?;
    let next_status = validated.status.unwrap_or(existing.status);
    let next_completed_at =
        resolve_completed_at(existing.completed_at, next_status, Timestamp::now());
    let updated = repo::update_disposition_in_tx(
        &mut tx,
        id,
        actor_id,
        &validated,
        next_status,
        next_completed_at,
    )
    .await?;
    tx.commit().await?;
    write_disposition_audit(
        state,
        &user.user_id,
        "correspondence-dispositions.update",
        updated.id,
        json!({
            "incomingLetterId": updated.incoming_letter_id,
            "status": updated.status,
        }),
    )
    .await;
    Ok(updated)
}
