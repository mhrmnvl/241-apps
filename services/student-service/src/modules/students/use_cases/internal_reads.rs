use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::students::domain::{
    StudentByUserDto, StudentDirectoryItemDto, StudentIdsInput, StudentOptionDto,
    StudentPublicSummaryDto, StudentRefDto, StudentStatus,
};
use crate::modules::students::repo::{identity_read, queries};
use crate::modules::students::use_cases::enrich::decorate_students;
use crate::state::StudentState;

const MAX_USER_IDS: usize = 200;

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
    if user_ids.len() > MAX_USER_IDS {
        return Err(AppError::bad_request("TOO_MANY_IDS").with("max", MAX_USER_IDS));
    }
    let rows = queries::list_by_user_ids(&state.pool, user_ids).await?;
    let students = decorate_students(state, rows).await?;
    Ok(students.into_iter().map(Into::into).collect())
}

pub(crate) async fn directory(
    state: &StudentState,
    status: Option<StudentStatus>,
) -> Result<Vec<StudentDirectoryItemDto>, AppError> {
    identity_read::list_directory(&state.pool, status).await
}

pub(crate) async fn by_ids(
    state: &StudentState,
    input: &StudentIdsInput,
) -> Result<Vec<StudentRefDto>, AppError> {
    input.validate()?;
    let rows = identity_read::list_refs_by_ids(&state.pool, &input.ids).await?;
    Ok(rows
        .into_iter()
        .map(|row| StudentRefDto {
            id: row.id,
            user_id: row.user_id,
            nis: row.nis,
        })
        .collect())
}

pub(crate) async fn public_summary(
    state: &StudentState,
) -> Result<StudentPublicSummaryDto, AppError> {
    identity_read::count_public_summary(&state.pool).await
}
