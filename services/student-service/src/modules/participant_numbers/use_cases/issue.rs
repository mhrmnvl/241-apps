use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments;
use crate::modules::participant_numbers::domain::{
    IssuanceCandidate, IssueParticipantNumbersResult, build_prefix, plan_issuance,
};
use crate::modules::participant_numbers::repo;
use crate::modules::students;
use crate::modules::students::domain::StudentIssueRef;
use crate::state::StudentState;

pub(crate) enum IssueParticipantNumbersError {
    InvalidSemesterMetadata(String),
    App(AppError),
}

impl From<AppError> for IssueParticipantNumbersError {
    fn from(err: AppError) -> Self {
        Self::App(err)
    }
}

pub(crate) async fn execute(
    state: &StudentState,
    semester_id: Uuid,
) -> Result<IssueParticipantNumbersResult, IssueParticipantNumbersError> {
    let Some(semester) = state
        .academic_lookup
        .find_semester_context(semester_id)
        .await?
    else {
        return Err(AppError::not_found(format!("Semester {semester_id} tidak ditemukan")).into());
    };

    let prefix =
        build_prefix(semester.academic_year_name.as_deref(), semester.sequence).map_err(|err| {
            IssueParticipantNumbersError::InvalidSemesterMetadata(err.message(semester_id))
        })?;

    let enrollments = enrollments::list_active_for_semester(&state.pool, semester_id).await?;
    if enrollments.is_empty() {
        return Ok(IssueParticipantNumbersResult {
            issued: 0,
            skipped: Vec::new(),
        });
    }

    let student_ids: Vec<Uuid> = enrollments.iter().map(|(sid, _)| *sid).collect();
    let refs = students::list_refs_by_ids(&state.pool, &student_ids).await?;
    if refs.is_empty() {
        return Ok(IssueParticipantNumbersResult {
            issued: 0,
            skipped: Vec::new(),
        });
    }

    let (candidates, skipped) = build_candidates(state, &enrollments, refs).await?;
    if candidates.is_empty() {
        return Ok(IssueParticipantNumbersResult { issued: 0, skipped });
    }

    let issued = repo::issue_with_lock(&state.pool, semester_id, |existing| {
        plan_issuance(&prefix, existing, &candidates)
    })
    .await?;

    Ok(IssueParticipantNumbersResult { issued, skipped })
}

async fn build_candidates(
    state: &StudentState,
    enrollments: &[(Uuid, Uuid)],
    refs: Vec<StudentIssueRef>,
) -> Result<(Vec<IssuanceCandidate>, Vec<Uuid>), AppError> {
    let user_ids = dedup_uuids(refs.iter().map(|item| item.user_id));
    let classroom_ids = dedup_uuids(enrollments.iter().map(|(_, cid)| *cid));
    let (profiles, classrooms) = tokio::try_join!(
        state.profile_lookup.find_by_user_ids(&user_ids),
        state.academic_lookup.list_classrooms_by_ids(&classroom_ids),
    )?;

    let classroom_by_student: HashMap<Uuid, Uuid> = enrollments.iter().copied().collect();
    let level_by_classroom: HashMap<Uuid, i32> = classrooms
        .into_iter()
        .filter_map(|item| item.grade_level.map(|level| (item.id, level)))
        .collect();
    let fallback_levels =
        resolve_fallback_grades(state, &refs, &classroom_by_student, &level_by_classroom).await?;

    let mut candidates = Vec::new();
    let mut skipped = Vec::new();
    for student in refs {
        let grade_level = classroom_by_student
            .get(&student.id)
            .and_then(|cid| level_by_classroom.get(cid).copied())
            .or_else(|| {
                student
                    .grade_id
                    .and_then(|gid| fallback_levels.get(&gid).copied())
            });
        let Some(grade_level) = grade_level else {
            skipped.push(student.id);
            continue;
        };
        let name = profiles
            .get(&student.user_id)
            .map(|profile| profile.name.trim())
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned);
        candidates.push(IssuanceCandidate {
            student_id: student.id,
            nis: student.nis,
            name,
            grade_level,
        });
    }
    Ok((candidates, skipped))
}

async fn resolve_fallback_grades(
    state: &StudentState,
    refs: &[StudentIssueRef],
    classroom_by_student: &HashMap<Uuid, Uuid>,
    level_by_classroom: &HashMap<Uuid, i32>,
) -> Result<HashMap<Uuid, i32>, AppError> {
    let fallback_ids = dedup_uuids(refs.iter().filter_map(|student| {
        let has_classroom_level = classroom_by_student
            .get(&student.id)
            .is_some_and(|cid| level_by_classroom.contains_key(cid));
        if has_classroom_level {
            None
        } else {
            student.grade_id
        }
    }));
    if fallback_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let grades = state
        .academic_lookup
        .list_grades_by_ids(&fallback_ids)
        .await?;
    Ok(grades
        .into_iter()
        .map(|grade| (grade.id, grade.level))
        .collect())
}

fn dedup_uuids(ids: impl Iterator<Item = Uuid>) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for id in ids {
        if seen.insert(id) {
            result.push(id);
        }
    }
    result
}
