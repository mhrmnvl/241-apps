use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::parents::repo;
use crate::modules::parents::use_cases::not_found_error;
use crate::state::StudentState;

pub(crate) async fn execute(state: &StudentState, id: Uuid) -> Result<(), AppError> {
    if !repo::soft_delete(&state.pool, id).await? {
        return Err(not_found_error(id));
    }
    Ok(())
}
