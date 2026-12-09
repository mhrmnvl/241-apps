use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::incoming::repo;
use crate::modules::incoming::use_cases::write_disposition_audit;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<(), AppError> {
    let actor_id = user.user_uuid()?;
    if !repo::soft_delete_disposition(&state.pool, id, actor_id).await? {
        return Err(AppError::not_found("Disposisi tidak ditemukan"));
    }
    write_disposition_audit(
        state,
        &user.user_id,
        "correspondence-dispositions.delete",
        id,
        json!({ "id": id }),
    )
    .await;
    Ok(())
}
