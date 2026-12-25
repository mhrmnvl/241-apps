use std::collections::HashSet;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::homeroom::access::{
    PERM_HOMEROOM_READ_ALL, PERM_SCORES_MANAGE, has_permission,
};
use crate::platform::academic_lookup::SupervisedClassroom;
use crate::shared::signers::resolve_homeroom_semester;
use crate::state::AssessmentState;

pub(crate) async fn list_homeroom_classrooms(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    semester_id: Option<Uuid>,
    mine_only: bool,
) -> Result<Vec<SupervisedClassroom>, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    if !mine_only && has_permission(user, PERM_HOMEROOM_READ_ALL) {
        return state.academic.list_semester_classrooms(semester.id).await;
    }
    let user_uuid = user.user_uuid()?;
    let Some(employee_id) = state
        .employee
        .find_employee_id_by_user_id(user_uuid)
        .await?
    else {
        return Ok(Vec::new());
    };
    state
        .academic
        .list_supervised_classrooms(employee_id, semester.id)
        .await
}

pub(crate) async fn list_final_score_classrooms(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    semester_id: Option<Uuid>,
) -> Result<Vec<SupervisedClassroom>, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    let full =
        has_permission(user, PERM_SCORES_MANAGE) || has_permission(user, PERM_HOMEROOM_READ_ALL);
    let all = state.academic.list_semester_classrooms(semester.id).await?;
    if full {
        return Ok(all);
    }
    let user_uuid = user.user_uuid()?;
    let Some(employee_id) = state
        .employee
        .find_employee_id_by_user_id(user_uuid)
        .await?
    else {
        return Ok(Vec::new());
    };
    let (supervised, taught) = tokio::try_join!(
        state
            .academic
            .list_supervised_classrooms(employee_id, semester.id),
        state
            .academic
            .list_teaching_assignments_by_employee(employee_id, semester.id),
    )?;
    let mut allowed: HashSet<Uuid> = supervised.into_iter().map(|c| c.id).collect();
    allowed.extend(taught.into_iter().map(|a| a.classroom_id));
    Ok(all
        .into_iter()
        .filter(|c| allowed.contains(&c.id))
        .collect())
}
