use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::platform::academic_lookup::ClassroomSummary;
use crate::shared::signers::{
    resolve_default_passing_score, resolve_homeroom_semester, resolve_print_school_header,
};
use crate::shared::types::PrintSchoolHeader;
use crate::state::AssessmentState;

pub(crate) const PERM_HOMEROOM_READ_ALL: &str = "homeroom-records.read-all";
pub(crate) const PERM_HOMEROOM_MANAGE_ALL: &str = "homeroom-records.manage-all";
pub(crate) const PERM_SCORES_MANAGE: &str = "student-scores.manage";
pub(crate) const PERM_SCORES_UPDATE: &str = "student-scores.update";

const HOMEROOM_REFUSED_MSG: &str =
    "Only the homeroom teacher of this class can access its homeroom records";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HomeroomScope {
    Read,
    Manage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SubjectAssignmentScope {
    pub semester_id: Uuid,
    pub teaching_assignment_id: Uuid,
}

#[derive(Debug, Clone)]
pub(crate) struct PrintHeaderData {
    pub class_name: String,
    pub semester_name: String,
    pub academic_year_name: String,
    pub school: PrintSchoolHeader,
    pub classroom: Option<ClassroomSummary>,
    pub default_passing_score: i32,
}

pub(crate) fn has_permission(user: &AuthenticatedUser, code: &str) -> bool {
    assert_permissions(user, &[code]).is_ok()
}

pub(crate) async fn ensure_homeroom_access(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Uuid,
    scope: HomeroomScope,
) -> Result<(), AppError> {
    let all_perm = match scope {
        HomeroomScope::Read => PERM_HOMEROOM_READ_ALL,
        HomeroomScope::Manage => PERM_HOMEROOM_MANAGE_ALL,
    };
    if has_permission(user, all_perm) {
        return Ok(());
    }
    let user_uuid = user.user_uuid()?;
    let Some(employee_id) = state.hr.find_employee_id_by_user_id(user_uuid).await? else {
        return Err(AppError::forbidden(HOMEROOM_REFUSED_MSG));
    };
    let supervises = state
        .academic
        .supervises_classroom(employee_id, classroom_id, semester_id)
        .await?;
    if !supervises {
        return Err(AppError::forbidden(HOMEROOM_REFUSED_MSG));
    }
    Ok(())
}

pub(crate) async fn resolve_subject_assignment(
    state: &AssessmentState,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<SubjectAssignmentScope, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    let Some(teaching_assignment_id) = state
        .academic
        .find_teaching_assignment_id(classroom_id, subject_id, semester.id)
        .await?
    else {
        return Err(AppError::not_found(
            "Belum ada pengampu mapel ini di kelas tersebut",
        ));
    };
    Ok(SubjectAssignmentScope {
        semester_id: semester.id,
        teaching_assignment_id,
    })
}

pub(crate) async fn assert_may_write_subject(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    scope: SubjectAssignmentScope,
    refusal: &str,
) -> Result<(), AppError> {
    if has_permission(user, PERM_SCORES_MANAGE) {
        return Ok(());
    }
    let user_uuid = user.user_uuid()?;
    let employee_id = state.hr.find_employee_id_by_user_id(user_uuid).await?;
    let taught = match employee_id {
        Some(emp_id) => {
            state
                .academic
                .list_teaching_assignments_by_employee(emp_id, scope.semester_id)
                .await?
        }
        None => Vec::new(),
    };
    if !taught.iter().any(|a| a.id == scope.teaching_assignment_id) {
        return Err(AppError::forbidden(refusal));
    }
    Ok(())
}

pub(crate) async fn resolve_print_header(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<PrintHeaderData, AppError> {
    let academic = state.academic.as_ref();
    let cls_ids = [classroom_id];
    let (classrooms, semester, school, default_passing_score) = tokio::try_join!(
        academic.list_classrooms(&cls_ids),
        academic.find_semester(semester_id),
        resolve_print_school_header(academic),
        resolve_default_passing_score(academic),
    )?;
    let classroom = classrooms.into_iter().next();
    let class_name = classroom
        .as_ref()
        .and_then(|c| c.name.clone().or_else(|| c.code.clone()))
        .unwrap_or_else(|| "-".to_owned());
    let semester_name = semester
        .as_ref()
        .and_then(|s| s.type_name.clone())
        .unwrap_or_else(|| "-".to_owned());
    let academic_year_name = semester
        .and_then(|s| s.academic_year_name)
        .unwrap_or_else(|| "-".to_owned());
    Ok(PrintHeaderData {
        class_name,
        semester_name,
        academic_year_name,
        school,
        classroom,
        default_passing_score,
    })
}
