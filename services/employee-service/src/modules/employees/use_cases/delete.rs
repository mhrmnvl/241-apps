use platform_core::error::AppError;
use uuid::Uuid;

use super::super::repo;
use crate::state::EmployeeState;

pub(crate) async fn execute(state: &EmployeeState, id: Uuid) -> Result<(), AppError> {
    let user_id = repo::commands::soft_delete(&state.pool, id).await?;
    if let Err(err) = state.account_provisioning.deprovision(user_id).await {
        if let Err(restore_err) = repo::commands::restore_soft_deleted(&state.pool, id).await {
            tracing::error!(
                employee_id = %id,
                error = %restore_err,
                "failed to restore soft-deleted employee after deprovision failure"
            );
        }
        return Err(err);
    }
    state.profile_lookup.invalidate(user_id).await;
    Ok(())
}
