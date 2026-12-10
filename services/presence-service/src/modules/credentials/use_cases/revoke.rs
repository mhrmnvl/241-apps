use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{CredentialStatusDto, RevokeCredentialInput, validate_reason};
use super::super::repo;
use crate::state::PresenceState;

pub(crate) async fn execute(
    state: &PresenceState,
    id: Uuid,
    input: RevokeCredentialInput,
) -> Result<CredentialStatusDto, AppError> {
    let reason = validate_reason(&input.reason)?;
    let row = repo::commands::revoke_active(&state.pool, id, &reason, state.clock.now()).await?;
    row.into_status_dto()
}
