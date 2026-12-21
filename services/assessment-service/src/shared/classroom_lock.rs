use platform_core::error::AppError;
use uuid::Uuid;

use crate::state::AssessmentState;

const ENROLLMENT_LIMIT: i64 = 2_000;
const LOCKED_MSG: &str =
    "Nilai kelas ini sudah dikunci. Buka kunci terlebih dahulu untuk mengubah nilai.";

pub(crate) async fn is_classroom_locked(
    state: &AssessmentState,
    enrollment_ids: &[Uuid],
) -> Result<bool, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(false);
    }
    let locked: bool = sqlx::query_scalar(
        "SELECT EXISTS( \
             SELECT 1 FROM report_cards \
             WHERE enrollment_id = ANY($1) \
               AND is_published = TRUE \
               AND deleted_at IS NULL \
         )",
    )
    .bind(enrollment_ids)
    .fetch_one(&state.pool)
    .await?;
    Ok(locked)
}

pub(crate) async fn ensure_enrollments_unlocked(
    state: &AssessmentState,
    enrollment_ids: &[Uuid],
) -> Result<(), AppError> {
    if is_classroom_locked(state, enrollment_ids).await? {
        return Err(AppError::conflict("CLASSROOM_LOCKED", LOCKED_MSG));
    }
    Ok(())
}

pub(crate) async fn ensure_classroom_unlocked(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<(), AppError> {
    let enrollments = state
        .enrollments
        .list_by_classroom(classroom_id, Some(semester_id), Some(ENROLLMENT_LIMIT))
        .await?;
    let ids: Vec<Uuid> = enrollments.into_iter().map(|e| e.id).collect();
    ensure_enrollments_unlocked(state, &ids).await
}

pub(crate) async fn ensure_assignment_unlocked(
    state: &AssessmentState,
    teaching_assignment_id: Uuid,
) -> Result<(), AppError> {
    let assignments = state
        .academic
        .list_teaching_assignments(&[teaching_assignment_id])
        .await?;
    let Some(ta) = assignments.first() else {
        return Ok(());
    };
    ensure_classroom_unlocked(state, ta.classroom_id, ta.semester_id).await
}
