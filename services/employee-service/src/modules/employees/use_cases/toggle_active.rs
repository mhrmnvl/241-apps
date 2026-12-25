use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::EmployeeAccountStatusDto;
use super::super::repo;
use crate::state::EmployeeState;

pub(crate) async fn execute(
    state: &EmployeeState,
    id: Uuid,
    is_active: bool,
) -> Result<EmployeeAccountStatusDto, AppError> {
    let user_id = repo::queries::find_user_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("EMPLOYEE_NOT_FOUND"))?;
    let account = state
        .account_provisioning
        .set_active(user_id, is_active)
        .await?;
    state.profile_lookup.invalidate(user_id).await;
    Ok(account)
}
