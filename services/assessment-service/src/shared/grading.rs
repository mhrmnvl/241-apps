use std::collections::{HashMap, HashSet};

use uuid::Uuid;

pub use super::grading_group::{
    ReportCardAssessmentItem, ReportCardClassroomRef, ReportCardScoreRow, ReportCardSubjectRef,
    ReportCardTeachingAssignment, SubmissionWeight, group_scores_by_subject,
};
pub use super::grading_rdm::{
    AssessedItem, FinalWeights, RdmParts, SUMATIF_TYPE_ORDER, SumatifGroup, SumatifLayout,
    SumatifPlan, final_weights_of, is_type_weighted, rdm_parts, round_half_up, sumatif_of,
    sumatif_plan_of, to_rdm_item_value, to_rdm_value,
};
pub use super::grading_summary::{
    SubjectGradeRow, calculate_subject_grades, calculate_total_average, class_averages,
    competency_text, dense_rank,
};
use crate::shared::types::{AssessmentType, PredicateLetter};

#[derive(Debug, Clone, PartialEq)]
pub struct ScoredAssessment {
    pub item_id: Uuid,
    pub name: String,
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
    pub assessed_items: Vec<AssessedItem>,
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

pub fn calculate_subject_score(input: &SubjectGradeInput) -> Option<f64> {
    if let Some(manual) = input.manual_score {
        return Some(f64::from(round_half_up(manual)));
    }
    let parts = rdm_parts(input);
    let weights = final_weights_of(&input.type_weights);
    let sumatif_weight = if parts.sumatif.is_some() {
        weights.sumatif
    } else {
        0.0
    };
    let sas_weight = if parts.sas.is_some() {
        weights.sas
    } else {
        0.0
    };
    let total = sumatif_weight + sas_weight;
    if total <= 0.0 {
        return None;
    }
    let sumatif_val = f64::from(parts.sumatif.unwrap_or(0));
    let sas_val = f64::from(parts.sas.unwrap_or(0));
    Some(f64::from(round_half_up(
        (sumatif_val * sumatif_weight + sas_val * sas_weight) / total,
    )))
}

pub fn scores_by_type(input: &SubjectGradeInput) -> HashMap<AssessmentType, f64> {
    let mut by_type: HashMap<AssessmentType, Vec<&ScoredAssessment>> = HashMap::new();
    for row in &input.assessments {
        if row.max_score > 0.0 && row.item_weight > 0.0 {
            by_type.entry(row.assessment_type).or_default().push(row);
        }
    }
    by_type
        .into_iter()
        .filter_map(|(t, rows)| {
            let total_w: f64 = rows.iter().map(|r| r.item_weight).sum();
            let weighted: f64 = rows
                .iter()
                .map(|r| (r.score / r.max_score) * 100.0 * r.item_weight)
                .sum();
            (total_w > 0.0).then(|| (t, round2(weighted / total_w)))
        })
        .collect()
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
    let mut seen = HashSet::new();
    input
        .assessed_items
        .iter()
        .map(|item| item.assessment_type)
        .filter(|&t| {
            input.type_weights.get(&t).copied().unwrap_or(0.0) > 0.0
                && !scored.contains(&t)
                && seen.insert(t)
        })
        .collect()
}
