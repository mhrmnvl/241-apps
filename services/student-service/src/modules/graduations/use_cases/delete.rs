use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::graduations::repo::commands;
use crate::modules::graduations::use_cases::not_found_error;
use crate::state::StudentState;

pub(crate) async fn execute(state: &StudentState, id: Uuid) -> Result<(), AppError> {
    if !commands::soft_delete(&state.pool, id).await? {
        return Err(not_found_error());
    }
    Ok(())
}
