use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::EmployeeDto;
use super::super::repo;
use super::enrich_one;
use crate::state::EmployeeState;

pub(crate) async fn by_id(state: &EmployeeState, id: Uuid) -> Result<EmployeeDto, AppError> {
    let record = repo::queries::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("EMPLOYEE_NOT_FOUND"))?;
    enrich_one(state, record).await
}

pub(crate) async fn by_user_id(
    state: &EmployeeState,
    user_id: Uuid,
) -> Result<EmployeeDto, AppError> {
    let record = repo::queries::find_by_user_id(&state.pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("ACCOUNT_NOT_LINKED_TO_EMPLOYEE"))?;
    enrich_one(state, record).await
}
