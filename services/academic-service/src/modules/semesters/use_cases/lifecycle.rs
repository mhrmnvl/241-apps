use platform_core::error::AppError;
use uuid::Uuid;

use super::dependents;
use crate::modules::semesters::domain::SemesterDto;
use crate::modules::semesters::repo::{commands, queries};
use crate::state::AcademicState;

pub(crate) async fn activate(state: &AcademicState, id: Uuid) -> Result<SemesterDto, AppError> {
    commands::activate_tx(&state.pool, id).await
}

pub(crate) async fn deactivate(state: &AcademicState, id: Uuid) -> Result<SemesterDto, AppError> {
    commands::deactivate_tx(&state.pool, id).await
}

pub(crate) async fn delete(state: &AcademicState, id: Uuid) -> Result<(), AppError> {
    let semester = queries::find_by_id(&state.pool, id).await?;
    if semester.is_active {
        return Err(AppError::bad_request("SEMESTER_ACTIVE"));
    }
    if let Some(dep) = dependents::find_first_dependent(state, id).await? {
        return Err(AppError::bad_request("SEMESTER_NOT_DELETABLE").with("dependent", &dep));
    }
    commands::soft_delete_tx(&state.pool, id).await
}
