use std::collections::HashSet;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::platform::academic_lookup::TeachingAssignmentDetail;
pub use crate::shared::grading::{
    AssessedItem, ReportCardAssessmentItem, ReportCardClassroomRef, ReportCardScoreRow,
    ReportCardSubjectRef, ReportCardTeachingAssignment, SubmissionWeight,
};
use crate::shared::types::AssessmentType;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SubmittedItemSnapshot {
    pub name: String,
    #[serde(rename = "type")]
    pub assessment_type: AssessmentType,
    pub weight: f64,
    pub max_score: f64,
    pub is_final_override: bool,
    pub material: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SubmittedScoreRow {
    pub enrollment_id: Uuid,
    pub assessment_item_id: Uuid,
    pub score: Option<f64>,
    pub original_score: Option<f64>,
    pub adjusted: bool,
    pub note: Option<String>,
    pub item: SubmittedItemSnapshot,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreSubmissionRecord {
    pub id: Uuid,
    pub teaching_assignment_id: Uuid,
    pub submitted_by_id: Option<Uuid>,
    pub submitted_at: Timestamp,
    pub weights: Vec<SubmissionWeight>,
    pub rows: Vec<SubmittedScoreRow>,
}

pub fn to_submitted_rows(live: &[ReportCardScoreRow]) -> Vec<SubmittedScoreRow> {
    live.iter()
        .map(|row| SubmittedScoreRow {
            enrollment_id: row.enrollment_id,
            assessment_item_id: row.assessment_item_id,
            score: row.score,
            original_score: row.original_score,
            adjusted: row.adjusted,
            note: row.note.clone(),
            item: SubmittedItemSnapshot {
                name: row.assessment_item.name.clone(),
                assessment_type: row.assessment_item.assessment_type,
                weight: row.assessment_item.weight,
                max_score: row.assessment_item.max_score,
                is_final_override: row.assessment_item.is_final_override,
                material: row.assessment_item.material.clone(),
            },
        })
        .collect()
}

fn submission_assessed_items(rows: &[SubmittedScoreRow]) -> Vec<AssessedItem> {
    let mut seen_ids = HashSet::new();
    let mut assessed_items = Vec::new();
    for row in rows {
        if row.score.is_some()
            && !row.item.is_final_override
            && seen_ids.insert(row.assessment_item_id)
        {
            assessed_items.push(AssessedItem {
                id: row.assessment_item_id,
                name: row.item.name.clone(),
                assessment_type: row.item.assessment_type,
                max_score: row.item.max_score,
            });
        }
    }
    assessed_items
}

pub fn to_report_card_rows(
    submission: &ScoreSubmissionRecord,
    enrollment_id: Uuid,
    assignment: &TeachingAssignmentDetail,
) -> Vec<ReportCardScoreRow> {
    let assessed_items = submission_assessed_items(&submission.rows);
    submission
        .rows
        .iter()
        .filter(|row| row.enrollment_id == enrollment_id)
        .map(|row| ReportCardScoreRow {
            id: format!(
                "{}:{}:{}",
                submission.id, row.enrollment_id, row.assessment_item_id
            ),
            enrollment_id: row.enrollment_id,
            assessment_item_id: row.assessment_item_id,
            score: row.score,
            original_score: row.original_score,
            adjusted: row.adjusted,
            note: row.note.clone(),
            assessment_item: ReportCardAssessmentItem {
                id: row.assessment_item_id,
                name: row.item.name.clone(),
                assessment_type: row.item.assessment_type,
                weight: row.item.weight,
                max_score: row.item.max_score,
                is_final_override: row.item.is_final_override,
                material: row.item.material.clone(),
                teaching_assignment: ReportCardTeachingAssignment {
                    id: assignment.id,
                    passing_score: assignment.passing_score,
                    subject: ReportCardSubjectRef {
                        id: assignment.subject_id,
                        name: assignment.subject_name.clone(),
                        code: assignment.subject_code.clone(),
                    },
                    classroom: ReportCardClassroomRef {
                        grade_id: assignment.classroom_grade_id,
                        academic_year_id: assignment.classroom_academic_year_id,
                    },
                    assessment_weights: submission.weights.clone(),
                    assessed_items: assessed_items.clone(),
                },
            },
        })
        .collect()
}
