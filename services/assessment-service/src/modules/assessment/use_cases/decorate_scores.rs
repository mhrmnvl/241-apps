use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use super::decorate::{dedup_ids, to_assignment_ref};
use crate::modules::assessment::models_items::{AssessmentUserProfileRefDto, AssessmentUserRefDto};
use crate::modules::assessment::models_scores::{
    StudentScoreAssessmentItemDto, StudentScoreDto, StudentScoreEnrollmentDto,
    StudentScoreStudentRefDto,
};
use crate::modules::assessment::repo::scores::StudentScoreRow;
use crate::platform::academic_lookup::TeachingAssignmentDetail;
use crate::platform::enrollment_lookup::EnrollmentSummary;
use crate::shared::types::AssessmentType;
use crate::state::AssessmentState;

fn to_enrollment_ref(enrollment: &EnrollmentSummary) -> StudentScoreEnrollmentDto {
    let user_id_str = enrollment
        .student_user_id
        .map(|uid| uid.to_string())
        .unwrap_or_default();
    let user = enrollment.student_user_id.map(|uid| AssessmentUserRefDto {
        id: uid,
        identifier: enrollment.student_nis.clone().unwrap_or_default(),
        is_active: true,
        profile: Some(AssessmentUserProfileRefDto {
            name: enrollment.student_name.clone().unwrap_or_default(),
        }),
    });
    StudentScoreEnrollmentDto {
        id: enrollment.id,
        student_id: enrollment.student_id,
        classroom_id: enrollment.classroom_id,
        semester_id: enrollment.semester_id,
        student: Some(StudentScoreStudentRefDto {
            id: enrollment.student_id,
            user_id: user_id_str,
            user,
        }),
    }
}

pub(crate) async fn decorate_scores(
    state: &AssessmentState,
    rows: Vec<StudentScoreRow>,
) -> Result<Vec<StudentScoreDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let enr_ids = dedup_ids(rows.iter().map(|r| r.enrollment_id));
    let ta_ids = dedup_ids(rows.iter().map(|r| r.item_teaching_assignment_id));
    let (enrollments, assignments) = tokio::try_join!(
        state.enrollments.list_by_ids(&enr_ids),
        state.academic.list_teaching_assignments(&ta_ids),
    )?;
    let enrollment_map: HashMap<Uuid, &EnrollmentSummary> =
        enrollments.iter().map(|e| (e.id, e)).collect();
    let assignment_map: HashMap<Uuid, &TeachingAssignmentDetail> =
        assignments.iter().map(|a| (a.id, a)).collect();
    let emp_user_ids = dedup_ids(assignments.iter().filter_map(|a| a.employee_user_id));
    let profiles = state.profiles.find_by_user_ids(&emp_user_ids).await?;

    rows.into_iter()
        .map(|row| {
            let assignment = assignment_map
                .get(&row.item_teaching_assignment_id)
                .copied();
            let enrollment = enrollment_map.get(&row.enrollment_id).copied();
            Ok(StudentScoreDto {
                assessment_item: Some(StudentScoreAssessmentItemDto {
                    teaching_assignment: assignment.map(|a| to_assignment_ref(a, &profiles)),
                    id: row.assessment_item_id,
                    teaching_assignment_id: row.item_teaching_assignment_id,
                    name: row.item_name,
                    assessment_type: AssessmentType::from_db(&row.item_type)?,
                    weight: row.item_weight,
                    max_score: row.item_max_score,
                    material: row.item_material,
                    kktp: row.item_kktp,
                }),
                enrollment: enrollment.map(to_enrollment_ref),
                id: row.id,
                enrollment_id: row.enrollment_id,
                assessment_item_id: row.assessment_item_id,
                score: row.adjusted_score.or(row.score),
                note: row.note,
                corrected_by_id: row.corrected_by_id,
                corrected_at: row.corrected_at.map(jiff_sqlx::Timestamp::to_jiff),
                created_at: row.created_at.to_jiff(),
                updated_at: row.updated_at.to_jiff(),
            })
        })
        .collect()
}
