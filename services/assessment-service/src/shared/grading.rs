use std::collections::{HashMap, HashSet};

use uuid::Uuid;

pub use super::grading_group::{
    ReportCardAssessmentItem, ReportCardClassroomRef, ReportCardScoreRow, ReportCardSubjectRef,
    ReportCardTeachingAssignment, SubmissionWeight, group_scores_by_subject,
};
pub use super::grading_summary::{
    SubjectGradeRow, calculate_subject_grades, calculate_total_average, competency_text, dense_rank,
};
use crate::shared::types::{AssessmentType, PredicateLetter};

#[derive(Debug, Clone, PartialEq)]
pub struct ScoredAssessment {
    pub assessment_type: AssessmentType,
    pub item_weight: f64,
    pub max_score: f64,
    pub score: f64,
    pub material: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SubjectGradeInput {
    pub subject_id: Uuid,
    pub subject_code: Option<String>,
    pub subject_name: String,
    pub passing_score: i32,
    pub type_weights: HashMap<AssessmentType, f64>,
    pub assessed_types: Vec<AssessmentType>,
    pub assessments: Vec<ScoredAssessment>,
    pub manual_score: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PredicateOutcome {
    pub predicate: PredicateLetter,
    pub description: &'static str,
    pub is_complete: bool,
}

pub fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

pub fn predicate_for(score: f64, passing_score: i32) -> PredicateOutcome {
    let safe_passing = f64::from(passing_score.clamp(0, 100));
    if score < safe_passing {
        return PredicateOutcome {
            predicate: PredicateLetter::D,
            description: "Kurang",
            is_complete: false,
        };
    }
    let interval = (100.0 - safe_passing) / 3.0;
    if interval <= 0.0 {
        return PredicateOutcome {
            predicate: PredicateLetter::A,
            description: "Sangat Baik",
            is_complete: true,
        };
    }
    if score < safe_passing + interval {
        return PredicateOutcome {
            predicate: PredicateLetter::C,
            description: "Cukup",
            is_complete: true,
        };
    }
    if score < safe_passing + interval * 2.0 {
        return PredicateOutcome {
            predicate: PredicateLetter::B,
            description: "Baik",
            is_complete: true,
        };
    }
    PredicateOutcome {
        predicate: PredicateLetter::A,
        description: "Sangat Baik",
        is_complete: true,
    }
}

fn score_for_type(assessments: &[&ScoredAssessment]) -> Option<f64> {
    let mut weighted = 0.0;
    let mut total_weight = 0.0;
    for assessment in assessments {
        if assessment.max_score <= 0.0 || assessment.item_weight <= 0.0 {
            continue;
        }
        let percentage = (assessment.score / assessment.max_score) * 100.0;
        weighted += percentage * assessment.item_weight;
        total_weight += assessment.item_weight;
    }
    if total_weight > 0.0 {
        Some(weighted / total_weight)
    } else {
        None
    }
}

fn group_by_type(
    assessments: &[ScoredAssessment],
) -> HashMap<AssessmentType, Vec<&ScoredAssessment>> {
    let mut by_type: HashMap<AssessmentType, Vec<&ScoredAssessment>> = HashMap::new();
    for assessment in assessments {
        by_type
            .entry(assessment.assessment_type)
            .or_default()
            .push(assessment);
    }
    by_type
}

pub fn scores_by_type(input: &SubjectGradeInput) -> HashMap<AssessmentType, f64> {
    let mut result = HashMap::new();
    for (assessment_type, assessments) in group_by_type(&input.assessments) {
        if let Some(score) = score_for_type(&assessments) {
            result.insert(assessment_type, round2(score));
        }
    }
    result
}

pub fn missing_types(input: &SubjectGradeInput) -> Vec<AssessmentType> {
    if input.type_weights.is_empty() {
        return Vec::new();
    }
    let scored: HashSet<AssessmentType> = input
        .assessments
        .iter()
        .filter(|item| item.max_score > 0.0 && item.item_weight > 0.0)
        .map(|item| item.assessment_type)
        .collect();
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for &assessment_type in &input.assessed_types {
        let weight = input
            .type_weights
            .get(&assessment_type)
            .copied()
            .unwrap_or(0.0);
        if weight > 0.0 && !scored.contains(&assessment_type) && seen.insert(assessment_type) {
            out.push(assessment_type);
        }
    }
    out
}

pub fn calculate_subject_score(input: &SubjectGradeInput) -> Option<f64> {
    if let Some(manual) = input.manual_score {
        return Some(manual);
    }
    let has_weights = !input.type_weights.is_empty();
    let mut weighted = 0.0;
    let mut total_weight = 0.0;
    for (assessment_type, assessments) in group_by_type(&input.assessments) {
        let type_weight = if has_weights {
            input
                .type_weights
                .get(&assessment_type)
                .copied()
                .unwrap_or(0.0)
        } else {
            1.0
        };
        if type_weight <= 0.0 {
            continue;
        }
        if let Some(type_score) = score_for_type(&assessments) {
            weighted += type_score * type_weight;
            total_weight += type_weight;
        }
    }
    if total_weight > 0.0 && has_weights {
        for assessment_type in missing_types(input) {
            total_weight += input
                .type_weights
                .get(&assessment_type)
                .copied()
                .unwrap_or(0.0);
        }
    }
    if total_weight > 0.0 {
        Some(weighted / total_weight)
    } else {
        None
    }
}
