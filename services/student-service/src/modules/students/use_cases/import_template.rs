use platform_core::error::AppError;
use tokio::task::spawn_blocking;

use crate::shared::excel::writer::build_import_template;
use crate::state::StudentState;

pub(crate) async fn execute(state: &StudentState) -> Result<Vec<u8>, AppError> {
    let (levels, classrooms) = tokio::try_join!(
        state.academic_lookup.list_grade_levels(),
        state.academic_lookup.list_classroom_codes(),
    )?;
    spawn_blocking(move || build_import_template(&levels, &classrooms))
        .await
        .map_err(|err| AppError::internal(format!("excel template task failed: {err}")))?
}
