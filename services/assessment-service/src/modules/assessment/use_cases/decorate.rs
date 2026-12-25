use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::assessment::models_items::{
    AssessmentClassroomRefDto, AssessmentEmployeeRefDto, AssessmentItemCountDto, AssessmentItemDto,
    AssessmentSubjectRefDto, AssessmentTeachingAssignmentRefDto, AssessmentUserProfileRefDto,
    AssessmentUserRefDto, GradingStatus,
};
use crate::modules::assessment::repo::items::{AssessmentItemRow, count_scores_by_items};
use crate::platform::academic_lookup::TeachingAssignmentDetail;
use crate::platform::profile_lookup::ProfileSummary;
use crate::shared::types::AssessmentType;
use crate::state::AssessmentState;

pub(super) fn dedup_ids(ids: impl Iterator<Item = Uuid>) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    ids.filter(|id| seen.insert(*id)).collect()
}

pub(super) fn to_assignment_ref(
    assignment: &TeachingAssignmentDetail,
    profiles: &HashMap<Uuid, ProfileSummary>,
) -> AssessmentTeachingAssignmentRefDto {
    let employee = assignment
        .employee_user_id
        .map(|uid| AssessmentEmployeeRefDto {
            id: assignment.employee_id,
            user_id: uid,
            user: profiles.get(&uid).map(|profile| AssessmentUserRefDto {
                id: profile.user_id,
                username: profile.username.clone(),
                is_active: profile.is_active,
                profile: Some(AssessmentUserProfileRefDto {
                    name: profile.name.clone(),
                }),
            }),
        });
    AssessmentTeachingAssignmentRefDto {
        id: assignment.id,
        employee_id: assignment.employee_id,
        classroom_id: assignment.classroom_id,
        subject_id: assignment.subject_id,
        semester_id: assignment.semester_id,
        passing_score: assignment.passing_score,
        subject: Some(AssessmentSubjectRefDto {
            id: assignment.subject_id,
            code: assignment.subject_code.clone(),
            name: assignment.subject_name.clone(),
        }),
        classroom: Some(AssessmentClassroomRefDto {
            id: assignment.classroom_id,
            code: assignment.classroom_code.clone(),
            name: assignment.classroom_name.clone(),
            grade_id: assignment.classroom_grade_id,
            academic_year_id: assignment.classroom_academic_year_id,
        }),
        employee,
    }
}

pub(crate) async fn decorate_items(
    state: &AssessmentState,
    rows: Vec<AssessmentItemRow>,
) -> Result<Vec<AssessmentItemDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let ta_ids = dedup_ids(rows.iter().map(|r| r.teaching_assignment_id));
    let item_ids = dedup_ids(rows.iter().map(|r| r.id));
    let (assignments, counts_by_item) = tokio::try_join!(
        state.academic.list_teaching_assignments(&ta_ids),
        count_scores_by_items(&state.pool, &item_ids),
    )?;

    let assignment_map: HashMap<Uuid, &TeachingAssignmentDetail> =
        assignments.iter().map(|a| (a.id, a)).collect();
    let emp_user_ids = dedup_ids(assignments.iter().filter_map(|a| a.employee_user_id));
    let profiles = state.profiles.find_by_user_ids(&emp_user_ids).await?;
    let student_counts = fetch_classroom_counts(state, &assignments).await?;

    rows.into_iter()
        .map(|row| {
            let assignment = assignment_map.get(&row.teaching_assignment_id).copied();
            let counts = counts_by_item.get(&row.id).copied().unwrap_or_default();
            let student_count = assignment.map(|a| {
                student_counts
                    .get(&(a.semester_id, a.classroom_id))
                    .copied()
                    .unwrap_or(0)
            });
            Ok(AssessmentItemDto {
                teaching_assignment: assignment.map(|a| to_assignment_ref(a, &profiles)),
                count: Some(AssessmentItemCountDto {
                    student_scores: counts.total,
                }),
                id: row.id,
                teaching_assignment_id: row.teaching_assignment_id,
                name: row.name,
                assessment_type: AssessmentType::from_db(&row.assessment_type)?,
                weight: row.weight,
                max_score: row.max_score,
                material: row.material,
                kktp: row.kktp,
                assessment_date: row.assessment_date.map(jiff_sqlx::Date::to_jiff),
                graded_count: Some(counts.graded),
                student_count,
                grading_status: student_count
                    .map(|students| GradingStatus::of(counts.graded, students)),
            })
        })
        .collect()
}

async fn fetch_classroom_counts(
    state: &AssessmentState,
    assignments: &[TeachingAssignmentDetail],
) -> Result<HashMap<(Uuid, Uuid), i64>, AppError> {
    let mut by_semester: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for a in assignments {
        by_semester
            .entry(a.semester_id)
            .or_default()
            .push(a.classroom_id);
    }
    let mut counts = HashMap::new();
    for (semester_id, classroom_ids) in by_semester {
        let unique = dedup_ids(classroom_ids.into_iter());
        for entry in state
            .enrollments
            .count_by_classrooms(&unique, semester_id)
            .await?
        {
            counts.insert((semester_id, entry.classroom_id), entry.count);
        }
    }
    Ok(counts)
}
