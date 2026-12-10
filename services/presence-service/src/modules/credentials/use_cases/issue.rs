use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{CredentialWithCodeDto, IssueCredentialInput};
use super::super::repo;
use super::{generate_credential_code, resolve_single_holder};
use crate::state::PresenceState;

pub(crate) async fn execute(
    state: &PresenceState,
    actor_id: Uuid,
    input: IssueCredentialInput,
) -> Result<CredentialWithCodeDto, AppError> {
    let holder = resolve_single_holder(state.profile_lookup.as_ref(), input.user_id).await?;
    let code = generate_credential_code();
    let now = state.clock.now();
    let row = repo::commands::insert_active(
        &state.pool,
        input.user_id,
        input.subject_type,
        &code,
        actor_id,
        now,
    )
    .await?;
    row.into_with_code_dto(holder)
}
