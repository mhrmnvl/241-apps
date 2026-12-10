use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{
    CredentialStatus, CredentialWithCodeDto, ReplaceCredentialInput, validate_reason,
};
use super::super::repo;
use super::{generate_credential_code, resolve_single_holder};
use crate::state::PresenceState;

pub(crate) async fn execute(
    state: &PresenceState,
    actor_id: Uuid,
    id: Uuid,
    input: ReplaceCredentialInput,
) -> Result<CredentialWithCodeDto, AppError> {
    let reason = validate_reason(&input.reason)?;
    let existing = repo::queries::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Kartu presensi tidak ditemukan"))?;
    if existing.status != CredentialStatus::Active.as_str() {
        return Err(AppError::conflict(
            "CREDENTIAL_INACTIVE",
            "Hanya kartu presensi aktif yang dapat diganti",
        ));
    }
    let holder = resolve_single_holder(state.profile_lookup.as_ref(), existing.user_id).await?;
    let new_code = generate_credential_code();
    let row = repo::commands::replace_active(
        &state.pool,
        id,
        &new_code,
        &reason,
        actor_id,
        state.clock.now(),
    )
    .await?;
    row.into_with_code_dto(holder)
}
