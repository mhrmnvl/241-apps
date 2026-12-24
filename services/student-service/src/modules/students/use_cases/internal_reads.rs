use platform_core::error::AppError;
use platform_core::ids::check_batch;
use uuid::Uuid;

use crate::modules::students::domain::{
    StudentByUserDto, StudentDirectoryItemDto, StudentIdsInput, StudentOptionDto,
    StudentPublicSummaryDto, StudentStatus,
};
use crate::modules::students::repo::{identity_read, queries};
use crate::modules::students::use_cases::enrich::decorate_students;
use crate::state::StudentState;

pub(crate) async fn by_user(
    state: &StudentState,
    user_id: Uuid,
) -> Result<StudentByUserDto, AppError> {
    identity_read::find_by_user(&state.pool, user_id).await
}

pub(crate) async fn by_user_ids(
    state: &StudentState,
    user_ids: &[Uuid],
) -> Result<Vec<StudentOptionDto>, AppError> {
    check_batch(user_ids.len())?;
    let rows = queries::list_by_user_ids(&state.pool, user_ids).await?;
    let students = decorate_students(state, rows).await?;
    Ok(students.into_iter().map(Into::into).collect())
}

pub(crate) async fn directory(
    state: &StudentState,
    status: Option<StudentStatus>,
) -> Result<Vec<StudentDirectoryItemDto>, AppError> {
    identity_read::list_directory(&state.pool, status, None).await
}

pub(crate) async fn by_ids(
    state: &StudentState,
    input: &StudentIdsInput,
) -> Result<Vec<StudentDirectoryItemDto>, AppError> {
    input.validate()?;
    identity_read::list_directory(&state.pool, None, Some(&input.ids)).await
}

pub(crate) async fn public_summary(
    state: &StudentState,
) -> Result<StudentPublicSummaryDto, AppError> {
    identity_read::count_public_summary(&state.pool).await
}
