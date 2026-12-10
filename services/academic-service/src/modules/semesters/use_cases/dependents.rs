use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::semesters::repo;
use crate::state::AcademicState;

pub(crate) async fn find_first_dependent(
    state: &AcademicState,
    semester_id: Uuid,
) -> Result<Option<&'static str>, AppError> {
    if state
        .student_lookup
        .count_enrollments_by_semester(semester_id)
        .await?
        > 0
    {
        return Ok(Some("student enrollments"));
    }
    repo::find_first_local_dependent(&state.pool, semester_id).await
}
