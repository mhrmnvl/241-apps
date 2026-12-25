use std::sync::Arc;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_schedules::domain::ExamSchedule;
use crate::shared::grading_scope::GradingScope;
use crate::shared::policy::{ExamCategory, category_of};
use crate::shared::teacher_scope::has_permission;
use crate::state::ExamState;

use super::scope_for;

const GRADING_MANAGE_ALL: &str = "exam-grading.manage-all";

async fn verify_grading_scope(
    scope: &mut GradingScope,
    schedule: &ExamSchedule,
) -> Result<(), AppError> {
    let allowed = scope
        .allows(
            schedule.subject_id.unwrap_or_else(Uuid::nil),
            schedule.classroom_id,
            schedule.semester_id,
        )
        .await?;
    if !allowed {
        return Err(AppError::forbidden("NOT_TEACHING_SUBJECT_IN_CLASSROOM"));
    }
    Ok(())
}

pub(crate) async fn assert_can_read_makeup(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule: &ExamSchedule,
) -> Result<(), AppError> {
    if scope_for(state, user)?.all_read() {
        return Ok(());
    }
    let mut grading = GradingScope::for_read(
        Arc::clone(&state.employee),
        Arc::clone(&state.academic),
        user,
    )
    .await?;
    verify_grading_scope(&mut grading, schedule).await
}

pub(crate) async fn assert_can_write_makeup(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule: &ExamSchedule,
) -> Result<(), AppError> {
    if scope_for(state, user)?.all_manage() || has_permission(user, GRADING_MANAGE_ALL) {
        return Ok(());
    }
    if category_of(schedule.exam_type) == ExamCategory::Exam {
        return Err(AppError::forbidden("EXAM_ADMIN_ONLY"));
    }
    let mut grading = GradingScope::for_write(
        Arc::clone(&state.employee),
        Arc::clone(&state.academic),
        user,
    )
    .await?;
    verify_grading_scope(&mut grading, schedule).await
}
