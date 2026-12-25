use std::collections::HashMap;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use super::auth_scope::ensure_can_read_assignment;
use crate::modules::assessment::models_scores::{
    RosterAssessmentItemDto, StudentScoreRosterDto, StudentScoreRosterItemDto,
};
use crate::modules::assessment::repo::scores::ItemEnrollmentScoreRow;
use crate::modules::assessment::repo::{items, scores};
use crate::platform::enrollment_lookup::{EnrollmentSearchQuery, EnrollmentSummary};
use crate::shared::types::AssessmentType;
use crate::state::AssessmentState;

fn build_roster_items(
    enrollments: Vec<EnrollmentSummary>,
    score_map: &HashMap<Uuid, ItemEnrollmentScoreRow>,
) -> Vec<StudentScoreRosterItemDto> {
    let mut items: Vec<StudentScoreRosterItemDto> = enrollments
        .into_iter()
        .map(|enr| {
            let found = score_map.get(&enr.id);
            StudentScoreRosterItemDto {
                enrollment_id: enr.id,
                student_name: enr.student_name.unwrap_or_else(|| "-".to_owned()),
                nis: enr.student_nis.unwrap_or_default(),
                nisn: enr.student_nisn.unwrap_or_default(),
                gender: enr.student_gender,
                score_id: found.map(|r| r.id),
                score: found.and_then(|r| r.score),
                adjusted_score: found.and_then(|r| r.adjusted_score),
                note: found.and_then(|r| r.note.clone()),
            }
        })
        .collect();
    items.sort_by(|a, b| {
        a.student_name
            .to_lowercase()
            .cmp(&b.student_name.to_lowercase())
            .then_with(|| a.student_name.cmp(&b.student_name))
            .then_with(|| a.enrollment_id.cmp(&b.enrollment_id))
    });
    items
}

pub(crate) async fn get_roster(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    assessment_item_id: Uuid,
) -> Result<StudentScoreRosterDto, AppError> {
    let item = items::find_item_by_id(&state.pool, assessment_item_id)
        .await?
        .ok_or_else(|| AppError::not_found("ASSESSMENT_NOT_FOUND"))?;
    ensure_can_read_assignment(state, user, item.teaching_assignment_id).await?;
    let assignments = state
        .academic
        .list_teaching_assignments(&[item.teaching_assignment_id])
        .await?;
    let enrollments = match assignments.first() {
        Some(ta) => {
            state
                .enrollments
                .search(&EnrollmentSearchQuery {
                    student_id: None,
                    classroom_id: Some(ta.classroom_id),
                    semester_id: Some(ta.semester_id),
                    limit: None,
                })
                .await?
        }
        None => Vec::new(),
    };
    let enrollment_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let score_rows =
        scores::find_scores_for_item_enrollments(&state.pool, item.id, &enrollment_ids).await?;
    let score_map: HashMap<Uuid, ItemEnrollmentScoreRow> = score_rows
        .into_iter()
        .map(|row| (row.enrollment_id, row))
        .collect();
    Ok(StudentScoreRosterDto {
        assessment_item: RosterAssessmentItemDto {
            id: item.id,
            name: item.name,
            assessment_type: AssessmentType::from_db(&item.assessment_type)?,
            weight: item.weight,
            max_score: item.max_score,
        },
        items: build_roster_items(enrollments, &score_map),
    })
}
