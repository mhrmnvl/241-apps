use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::state::AssessmentState;

pub(crate) const PERM_SCORES_READ_ALL: &str = "student-scores.read-all";

pub(crate) fn outside_class() -> AppError {
    AppError::forbidden("CLASS_TEACHERS_ONLY")
}

pub(crate) fn has_permission(user: &AuthenticatedUser, code: &str) -> bool {
    assert_permissions(user, &[code]).is_ok()
}

pub(crate) async fn may_edit_assignment(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    teaching_assignment_id: Uuid,
) -> Result<bool, AppError> {
    if has_permission(user, "student-scores.manage") {
        return Ok(true);
    }
    let user_uuid = user.user_uuid()?;
    let Some(employee_id) = state
        .employee
        .find_employee_id_by_user_id(user_uuid)
        .await?
    else {
        return Ok(false);
    };
    state
        .academic
        .teaching_assignment_belongs_to(teaching_assignment_id, employee_id)
        .await
}

pub(crate) async fn ensure_can_manage_assignment(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    teaching_assignment_id: Uuid,
) -> Result<(), AppError> {
    if may_edit_assignment(state, user, teaching_assignment_id).await? {
        Ok(())
    } else {
        Err(AppError::forbidden("SUBJECT_TEACHER_ONLY"))
    }
}

pub(crate) async fn readable_assignments(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    let employee_id = state
        .employee
        .find_employee_id_by_user_id(user.user_uuid()?)
        .await?
        .ok_or_else(outside_class)?;
    let assignments = state
        .academic
        .list_teaching_assignments_by_classroom(classroom_id, semester_id)
        .await?;
    let supervises = has_permission(user, "homeroom-records.manage")
        && state
            .academic
            .supervises_classroom(employee_id, classroom_id, semester_id)
            .await?;
    let readable: Vec<Uuid> = assignments
        .into_iter()
        .filter(|ta| supervises || ta.employee_id == employee_id)
        .map(|ta| ta.id)
        .collect();
    if readable.is_empty() {
        return Err(outside_class());
    }
    Ok(readable)
}

pub(crate) async fn ensure_can_read_assignment(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    teaching_assignment_id: Uuid,
) -> Result<(), AppError> {
    if has_permission(user, PERM_SCORES_READ_ALL) {
        return Ok(());
    }
    let assignments = state
        .academic
        .list_teaching_assignments(&[teaching_assignment_id])
        .await?;
    let ta = assignments.first().ok_or_else(outside_class)?;
    let readable = readable_assignments(state, user, ta.classroom_id, ta.semester_id).await?;
    if readable.contains(&teaching_assignment_id) {
        Ok(())
    } else {
        Err(outside_class())
    }
}
