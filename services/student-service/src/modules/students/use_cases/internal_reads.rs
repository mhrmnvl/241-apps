use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::students::domain::{
    StudentByUserDto, StudentDirectoryItemDto, StudentIdsInput, StudentPublicSummaryDto,
    StudentRefDto, StudentStatus,
};
use crate::modules::students::repo::identity_read;
use crate::state::StudentState;

pub(crate) async fn by_user(
    state: &StudentState,
    user_id: Uuid,
) -> Result<StudentByUserDto, AppError> {
    identity_read::find_by_user(&state.pool, user_id).await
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
