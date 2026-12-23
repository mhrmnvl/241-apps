use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments::repo::commands;
use crate::state::StudentState;

pub(crate) async fn execute(state: &StudentState, id: Uuid) -> Result<(), AppError> {
    let deleted = commands::soft_delete(&state.pool, id).await?;
    if !deleted {
        return Err(AppError::not_found("ENROLLMENT_NOT_FOUND"));
    }
    Ok(())
}
