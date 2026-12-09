use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::incoming::repo;
use crate::modules::incoming::use_cases::write_incoming_audit;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<(), AppError> {
    let actor_id = user.user_uuid()?;
    let mut tx = state.pool.begin().await?;
    let deleted = repo::soft_delete_incoming_with_dispositions_in_tx(&mut tx, id, actor_id).await?;
    if !deleted {
        return Err(AppError::not_found("Surat masuk tidak ditemukan"));
    }
    tx.commit().await?;
    write_incoming_audit(
        state,
        &user.user_id,
        "correspondence-incoming.delete",
        id,
        json!({ "id": id }),
    )
    .await;
    Ok(())
}
