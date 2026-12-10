use std::sync::Arc;

use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_schedules::domain::ExamSchedule;
use crate::shared::grading_scope::GradingScope;
use crate::shared::policy::{ExamCategory, category_of};
use crate::shared::teacher_scope::has_permission;
use crate::state::ExamState;

use super::scope_for;

const GRADING_MANAGE_ALL: &str = "exam-grading.manage-all";
const ERR_EXAM_ADMIN_ONLY: &str =
    "Jadwal ujian hanya dapat dikelola oleh panitia atau admin ujian.";
const ERR_NOT_TEACHING: &str = "Anda tidak mengajar mapel ini di kelas ini";

async fn verify_grading_scope(
    scope: &mut GradingScope,
    schedule: &ExamSchedule,
) -> Result<(), ExamError> {
    let allowed = scope
        .allows(
            schedule.subject_id.unwrap_or_else(Uuid::nil),
            schedule.classroom_id,
            schedule.semester_id,
        )
        .await?;
    if !allowed {
        return Err(ExamError::forbidden(ERR_NOT_TEACHING));
    }
    Ok(())
}

pub(crate) async fn assert_can_read_makeup(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule: &ExamSchedule,
) -> Result<(), ExamError> {
    if scope_for(state, user)?.all_read() {
        return Ok(());
    }
    let mut grading =
        GradingScope::for_read(Arc::clone(&state.hr), Arc::clone(&state.academic), user).await?;
    verify_grading_scope(&mut grading, schedule).await
}

pub(crate) async fn assert_can_write_makeup(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule: &ExamSchedule,
) -> Result<(), ExamError> {
    if scope_for(state, user)?.all_manage() || has_permission(user, GRADING_MANAGE_ALL) {
        return Ok(());
    }
    if category_of(schedule.exam_type) == ExamCategory::Exam {
        return Err(ExamError::forbidden_code(
            "EXAM_ADMIN_ONLY",
            ERR_EXAM_ADMIN_ONLY,
        ));
    }
    let mut grading =
        GradingScope::for_write(Arc::clone(&state.hr), Arc::clone(&state.academic), user).await?;
    verify_grading_scope(&mut grading, schedule).await
}
