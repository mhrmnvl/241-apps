use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::state::AssessmentState;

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
