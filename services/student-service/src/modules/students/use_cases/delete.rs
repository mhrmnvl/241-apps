use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::students::repo::{queries, update_commands};
use crate::state::StudentState;

pub(crate) async fn execute(state: &StudentState, id: Uuid) -> Result<(), AppError> {
    let user_id = queries::find_user_id_by_student_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("STUDENT_NOT_FOUND"))?;
    let deleted = update_commands::soft_delete(&state.pool, id).await?;
    if !deleted {
        return Err(AppError::not_found("STUDENT_NOT_FOUND"));
    }
    state.account_provisioning.deprovision(user_id).await?;
    Ok(())
}
