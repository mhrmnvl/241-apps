use platform_core::error::AppError;
use tokio::task::spawn_blocking;

use crate::shared::excel::writer::build_import_template;
use crate::state::StudentState;

pub(crate) async fn execute(state: &StudentState) -> Result<Vec<u8>, AppError> {
    let (grades, classrooms) = tokio::try_join!(
        state.academic_lookup.list_active_grades(),
        state.academic_lookup.list_active_classrooms(),
    )?;
    let levels: Vec<i32> = grades.into_iter().map(|g| g.level).collect();
    let classrooms: Vec<String> = classrooms.into_iter().map(|c| c.code).collect();
    spawn_blocking(move || build_import_template(&levels, &classrooms))
        .await
        .map_err(|err| AppError::internal(format!("excel template task failed: {err}")))?
}
