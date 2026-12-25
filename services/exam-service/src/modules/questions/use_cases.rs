use std::collections::{HashMap, HashSet};

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::questions::domain::{
    LabelledPair, PinnedQuestion, QuestionDetail, QuestionPin, QuestionScopeView,
};
use crate::modules::questions::repo;
use crate::platform::employee::{EmployeeLookupPort, EmployeeRef};
use crate::platform::identity::{IdentityDirectoryPort, ProfileSummary};
use crate::shared::teacher_scope::{TeacherScope, TeacherScopeResult};
use crate::state::ExamState;

const MAX_AUTHOR_BATCH: usize = 200;

pub(crate) async fn get_question_scope(
    state: &ExamState,
    user: &AuthenticatedUser,
) -> Result<QuestionScopeView, AppError> {
    let scope = TeacherScope::for_user(&*state.employee, &*state.academic, user).await?;
    let user_id = user.user_uuid()?;
    let employee_id = state.employee.find_employee_id_by_user_id(user_id).await?;
    let TeacherScopeResult::Scoped(raw_pairs) = scope else {
        return Ok(QuestionScopeView {
            all: true,
            employee_id,
            pairs: Vec::new(),
        });
    };

    let mut seen_grades = HashSet::new();
    let grade_ids: Vec<Uuid> = raw_pairs
        .iter()
        .map(|p| p.grade_id)
        .filter(|id| seen_grades.insert(*id))
        .collect();
    let grades = state.academic.grades_by_ids(&grade_ids).await?;
    let grade_map: HashMap<Uuid, (i32, Option<String>)> = grades
        .into_iter()
        .map(|g| (g.id, (g.level, g.name)))
        .collect();

    let pairs = raw_pairs
        .into_iter()
        .map(|pair| {
            let grade = grade_map.get(&pair.grade_id);
            LabelledPair {
                subject_id: pair.subject_id,
                subject_name: Some(pair.subject_name),
                grade_id: pair.grade_id,
                grade_level: grade.map(|(level, _)| *level),
                grade_name: grade.and_then(|(_, name)| name.clone()),
            }
        })
        .collect();
    Ok(QuestionScopeView {
        all: false,
        employee_id,
        pairs,
    })
}

pub async fn resolve_author(
    employee: &dyn EmployeeLookupPort,
    user: &AuthenticatedUser,
    manage_all: bool,
    requested: Option<Uuid>,
) -> Result<Uuid, AppError> {
    let user_id = user.user_uuid()?;
    let own = employee.find_employee_id_by_user_id(user_id).await?;

    if !manage_all {
        let own = own.ok_or_else(|| AppError::forbidden("ACCOUNT_NOT_LINKED_TO_EMPLOYEE"))?;
        if requested.is_some_and(|req| req != own) {
            return Err(AppError::forbidden("AUTHOR_CHOICE_FORBIDDEN"));
        }
        return Ok(own);
    }

    if let Some(req) = requested {
        if !employee.employee_exists(req).await? {
            return Err(AppError::bad_request("QUESTION_AUTHOR_NOT_FOUND"));
        }
        return Ok(req);
    }
    own.ok_or_else(|| AppError::bad_request("QUESTION_AUTHOR_REQUIRED"))
}

fn dedup_limited_ids(employee_ids: &[Uuid]) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    employee_ids
        .iter()
        .copied()
        .filter(|id| seen.insert(*id))
        .take(MAX_AUTHOR_BATCH)
        .collect()
}

async fn fetch_employees_best_effort(
    employee: &dyn EmployeeLookupPort,
    ids: &[Uuid],
) -> Vec<EmployeeRef> {
    match employee.employees_by_ids(ids).await {
        Ok(rows) => rows,
        Err(err) => {
            tracing::warn!(error = %err, "author lookup failed at employee-service");
            Vec::new()
        }
    }
}

async fn fetch_profiles_best_effort(
    identity: &dyn IdentityDirectoryPort,
    user_ids: &[Uuid],
) -> Vec<ProfileSummary> {
    match identity.profiles_by_user_ids(user_ids).await {
        Ok(rows) => rows,
        Err(err) => {
            tracing::warn!(error = %err, "author lookup failed at identity-service");
            Vec::new()
        }
    }
}

pub async fn lookup_author_names(
    employee: &dyn EmployeeLookupPort,
    identity: &dyn IdentityDirectoryPort,
    employee_ids: &[Uuid],
) -> HashMap<Uuid, String> {
    let ids = dedup_limited_ids(employee_ids);
    if ids.is_empty() {
        return HashMap::new();
    }
    let employees = fetch_employees_best_effort(employee, &ids).await;
    if employees.is_empty() {
        return HashMap::new();
    }
    let user_ids: Vec<Uuid> = employees.iter().map(|e| e.user_id).collect();
    let profiles = fetch_profiles_best_effort(identity, &user_ids).await;
    let names_by_user: HashMap<Uuid, String> =
        profiles.into_iter().map(|p| (p.user_id, p.name)).collect();
    employees
        .into_iter()
        .filter_map(|e| {
            names_by_user
                .get(&e.user_id)
                .map(|name| (e.id, name.clone()))
        })
        .collect()
}

pub async fn find_pinned_versions(
    pool: &PgPool,
    pins: &[QuestionPin],
) -> Result<Vec<PinnedQuestion>, AppError> {
    repo::find_pinned_versions(pool, pins).await
}

pub async fn find_question_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<QuestionDetail>, AppError> {
    repo::find_by_id(pool, id).await
}
