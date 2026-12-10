use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::graduations::domain::StudentGraduationDto;
use crate::modules::graduations::repo::queries;
use crate::modules::graduations::use_cases::{decorate_one, not_found_error};
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    id: Uuid,
) -> Result<StudentGraduationDto, AppError> {
    let row = queries::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(not_found_error)?;
    decorate_one(state, row).await
}
