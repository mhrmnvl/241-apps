use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::grading::{AssessedItem, ScoredAssessment, SubjectGradeInput};
use crate::shared::types::AssessmentType;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SubmissionWeight {
    #[serde(rename = "type")]
    pub assessment_type: AssessmentType,
    pub weight: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportCardSubjectRef {
    pub id: Uuid,
    pub name: String,
    pub code: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportCardClassroomRef {
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportCardTeachingAssignment {
    pub id: Uuid,
    pub passing_score: Option<i32>,
    pub subject: ReportCardSubjectRef,
    pub classroom: ReportCardClassroomRef,
    pub assessment_weights: Vec<SubmissionWeight>,
    pub assessed_items: Vec<AssessedItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportCardAssessmentItem {
    pub id: Uuid,
    pub name: String,
    #[serde(rename = "type")]
    pub assessment_type: AssessmentType,
    pub weight: f64,
    pub max_score: f64,
    pub is_final_override: bool,
    pub material: Option<String>,
    pub teaching_assignment: ReportCardTeachingAssignment,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportCardScoreRow {
    pub id: String,
    pub enrollment_id: Uuid,
    pub assessment_item_id: Uuid,
    pub score: Option<f64>,
    pub original_score: Option<f64>,
    pub adjusted: bool,
    pub note: Option<String>,
    pub assessment_item: ReportCardAssessmentItem,
}

fn init_subject_input(
    assignment: &ReportCardTeachingAssignment,
    passing_score: i32,
) -> SubjectGradeInput {
    let type_weights = assignment
        .assessment_weights
        .iter()
        .map(|w| (w.assessment_type, w.weight))
        .collect();
    SubjectGradeInput {
        subject_id: assignment.subject.id,
        subject_code: assignment.subject.code.clone(),
        subject_name: assignment.subject.name.clone(),
        passing_score,
        type_weights,
        assessed_items: assignment.assessed_items.clone(),
        assessments: Vec::new(),
        manual_score: None,
    }
}

pub fn group_scores_by_subject<F>(
    scores: &[ReportCardScoreRow],
    mut passing_score_of: F,
) -> Vec<SubjectGradeInput>
where
    F: FnMut(&ReportCardTeachingAssignment, Uuid) -> i32,
{
    let mut out: Vec<SubjectGradeInput> = Vec::new();
    let mut index_by_subject: HashMap<Uuid, usize> = HashMap::new();
    for row in scores {
        let Some(score) = row.score else {
            continue;
        };
        let item = &row.assessment_item;
        let assignment = &item.teaching_assignment;
        let subject_id = assignment.subject.id;
        let idx = if let Some(existing) = index_by_subject.get(&subject_id).copied() {
            existing
        } else {
            let idx = out.len();
            let passing_score = passing_score_of(assignment, subject_id);
            out.push(init_subject_input(assignment, passing_score));
            index_by_subject.insert(subject_id, idx);
            idx
        };
        let entry = &mut out[idx];
        if item.is_final_override {
            let max_score = if item.max_score > 0.0 {
                item.max_score
            } else {
                100.0
            };
            entry.manual_score = Some((score / max_score) * 100.0);
            continue;
        }
        entry.assessments.push(ScoredAssessment {
            item_id: item.id,
            name: item.name.clone(),
            assessment_type: item.assessment_type,
            item_weight: item.weight,
            max_score: item.max_score,
            score,
            material: item.material.clone(),
        });
    }
    out
}
