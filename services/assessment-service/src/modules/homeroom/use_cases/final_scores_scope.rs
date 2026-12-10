use std::collections::{HashMap, HashSet};

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use super::final_scores_build::blank_subject_shell;
use crate::modules::homeroom::access::{
    PERM_HOMEROOM_READ_ALL, PERM_SCORES_MANAGE, PERM_SCORES_UPDATE, has_permission,
};
use crate::modules::homeroom::dtos_final::FinalScoreSubjectDto;
use crate::platform::academic_lookup::{PassingScoreQuery, TeachingAssignmentDetail};
use crate::state::AssessmentState;

const FINAL_SCORES_REFUSED_MSG: &str =
    "Only the homeroom teacher of this class or a teacher of its subjects can see its final scores";

pub(super) enum EditableScope {
    All,
    Subset(HashSet<Uuid>),
}

impl EditableScope {
    pub(super) fn contains(&self, subject_id: Uuid) -> bool {
        match self {
            Self::All => true,
            Self::Subset(set) => set.contains(&subject_id),
        }
    }
}

pub(super) struct FinalScoresScope {
    pub taught: Option<HashMap<Uuid, TeachingAssignmentDetail>>,
    pub editable: EditableScope,
}

async fn resolve_taught_assignments(
    state: &AssessmentState,
    emp_id: Option<Uuid>,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<
    (
        Option<HashMap<Uuid, TeachingAssignmentDetail>>,
        Option<Vec<TeachingAssignmentDetail>>,
    ),
    AppError,
> {
    let Some(eid) = emp_id else {
        return Err(AppError::forbidden(FINAL_SCORES_REFUSED_MSG));
    };
    if state
        .academic
        .supervises_classroom(eid, classroom_id, semester_id)
        .await?
    {
        return Ok((None, None));
    }
    let list: Vec<TeachingAssignmentDetail> = state
        .academic
        .list_teaching_assignments_by_employee(eid, semester_id)
        .await?
        .into_iter()
        .filter(|a| a.classroom_id == classroom_id)
        .collect();
    if list.is_empty() {
        return Err(AppError::forbidden(FINAL_SCORES_REFUSED_MSG));
    }
    let map = list.iter().map(|a| (a.subject_id, a.clone())).collect();
    Ok((Some(map), Some(list)))
}

async fn resolve_editable(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Uuid,
    emp_id: Option<Uuid>,
    cached_taught: Option<Vec<TeachingAssignmentDetail>>,
) -> Result<EditableScope, AppError> {
    if has_permission(user, PERM_SCORES_MANAGE) {
        return Ok(EditableScope::All);
    }
    if !has_permission(user, PERM_SCORES_UPDATE) {
        return Ok(EditableScope::Subset(HashSet::new()));
    }
    if let Some(list) = cached_taught {
        return Ok(EditableScope::Subset(
            list.into_iter().map(|a| a.subject_id).collect(),
        ));
    }
    let Some(eid) = emp_id else {
        return Ok(EditableScope::Subset(HashSet::new()));
    };
    let taught = state
        .academic
        .list_teaching_assignments_by_employee(eid, semester_id)
        .await?;
    Ok(EditableScope::Subset(
        taught
            .into_iter()
            .filter(|a| a.classroom_id == classroom_id)
            .map(|a| a.subject_id)
            .collect(),
    ))
}

pub(super) async fn resolve_scope(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<FinalScoresScope, AppError> {
    let full =
        has_permission(user, PERM_SCORES_MANAGE) || has_permission(user, PERM_HOMEROOM_READ_ALL);
    let needs_emp = !full
        || (!has_permission(user, PERM_SCORES_MANAGE) && has_permission(user, PERM_SCORES_UPDATE));
    let emp_id = if needs_emp {
        state
            .hr
            .find_employee_id_by_user_id(user.user_uuid()?)
            .await?
    } else {
        None
    };
    let (taught, cached_taught) = if full {
        (None, None)
    } else {
        resolve_taught_assignments(state, emp_id, classroom_id, semester_id).await?
    };
    let editable = resolve_editable(
        state,
        user,
        classroom_id,
        semester_id,
        emp_id,
        cached_taught,
    )
    .await?;
    Ok(FinalScoresScope { taught, editable })
}

pub(super) async fn seed_taught_subjects(
    state: &AssessmentState,
    taught: Option<&HashMap<Uuid, TeachingAssignmentDetail>>,
    default_passing_score: i32,
) -> Result<(HashMap<Uuid, FinalScoreSubjectDto>, HashMap<Uuid, Uuid>), AppError> {
    let mut subjects = HashMap::new();
    let mut assignment_by_subject = HashMap::new();
    let Some(taught_map) = taught else {
        return Ok((subjects, assignment_by_subject));
    };
    let queries: Vec<PassingScoreQuery> = taught_map
        .values()
        .filter(|a| a.passing_score.is_none())
        .map(|a| PassingScoreQuery {
            grade_id: a.classroom_grade_id,
            academic_year_id: a.classroom_academic_year_id,
            subject_id: a.subject_id,
        })
        .collect();
    let resolved: HashMap<Uuid, i32> = if queries.is_empty() {
        HashMap::new()
    } else {
        state
            .academic
            .find_passing_scores(&queries)
            .await?
            .into_iter()
            .map(|r| (r.subject_id, r.passing_score))
            .collect()
    };
    for assignment in taught_map.values() {
        assignment_by_subject.insert(assignment.subject_id, assignment.id);
        subjects.insert(
            assignment.subject_id,
            blank_subject_shell(
                assignment.subject_id,
                assignment.subject_name.clone(),
                assignment.subject_code.clone(),
                assignment
                    .passing_score
                    .or_else(|| resolved.get(&assignment.subject_id).copied())
                    .unwrap_or(default_passing_score),
            ),
        );
    }
    Ok((subjects, assignment_by_subject))
}
