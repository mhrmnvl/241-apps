use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::grading::SubjectGradeInput;
pub use super::grading_summative::{
    SUMMATIVE_TYPE_ORDER, SummativeGroup, SummativeLayout, SummativePlan, is_type_weighted,
    summative_of, summative_plan_of,
};
use crate::shared::types::AssessmentType;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssessedItem {
    pub id: Uuid,
    pub name: String,
    #[serde(rename = "type")]
    pub assessment_type: AssessmentType,
    pub max_score: f64,
}

pub const DEFAULT_SUMMATIVE_WEIGHT: f64 = 60.0;
pub const DEFAULT_SAS_WEIGHT: f64 = 40.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FinalWeights {
    pub summative: f64,
    pub sas: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RdmParts {
    pub summative: Option<i32>,
    pub sas: Option<i32>,
    pub missing_item_ids: Vec<Uuid>,
}

pub fn round_half_up(value: f64) -> i32 {
    if !value.is_finite() {
        return 0;
    }
    let fixed = (value * 1_000_000.0).round() / 1_000_000.0;
    let floored = (fixed + 0.5)
        .floor()
        .clamp(f64::from(i32::MIN), f64::from(i32::MAX));
    #[expect(clippy::cast_possible_truncation, reason = "clamped to i32 range")]
    {
        floored as i32
    }
}

pub fn to_rdm_value(score: f64, max_score: f64) -> i32 {
    if max_score <= 0.0 || !score.is_finite() || !max_score.is_finite() {
        return 0;
    }
    round_half_up((score / max_score) * 100.0).clamp(0, 100)
}

pub fn to_rdm_item_value(score: Option<f64>, max_score: f64) -> i32 {
    match score {
        None => 0,
        Some(value) => to_rdm_value(value, max_score),
    }
}

pub(super) fn len_f64(len: usize) -> f64 {
    f64::from(u32::try_from(len).unwrap_or(u32::MAX))
}

pub(super) fn mean_ints(values: impl ExactSizeIterator<Item = i32>) -> f64 {
    let count = values.len();
    if count == 0 {
        return 0.0;
    }
    let sum: f64 = values.map(f64::from).sum();
    sum / len_f64(count)
}

pub fn final_weights_of<S: BuildHasher>(
    type_weights: &HashMap<AssessmentType, f64, S>,
) -> FinalWeights {
    let mut summative = 0.0;
    let mut sas = 0.0;
    for (&assessment_type, &weight) in type_weights {
        if assessment_type == AssessmentType::Final {
            sas += weight;
        } else {
            summative += weight;
        }
    }
    if summative + sas > 0.0 {
        FinalWeights { summative, sas }
    } else {
        FinalWeights {
            summative: DEFAULT_SUMMATIVE_WEIGHT,
            sas: DEFAULT_SAS_WEIGHT,
        }
    }
}

fn assessed_items_of(input: &SubjectGradeInput) -> Vec<AssessedItem> {
    let mut seen = HashSet::with_capacity(input.assessed_items.len() + input.assessments.len());
    let mut items = Vec::with_capacity(input.assessed_items.len() + input.assessments.len());
    for item in &input.assessed_items {
        if seen.insert(item.id) {
            items.push(item.clone());
        }
    }
    for row in &input.assessments {
        if seen.insert(row.item_id) {
            items.push(AssessedItem {
                id: row.item_id,
                name: row.name.clone(),
                assessment_type: row.assessment_type,
                max_score: row.max_score,
            });
        }
    }
    items
}

pub fn rdm_parts(input: &SubjectGradeInput) -> RdmParts {
    let scored: HashMap<Uuid, f64> = input
        .assessments
        .iter()
        .map(|row| (row.item_id, row.score))
        .collect();
    let items: Vec<AssessedItem> = assessed_items_of(input)
        .into_iter()
        .filter(|item| item.max_score > 0.0)
        .collect();
    let value_of = |item: &AssessedItem| -> i32 {
        scored
            .get(&item.id)
            .map_or(0, |&score| to_rdm_value(score, item.max_score))
    };
    let summative = summative_of(&items, |i| i.assessment_type, value_of, &input.type_weights);
    let sas_values: Vec<i32> = items
        .iter()
        .filter(|item| item.assessment_type == AssessmentType::Final)
        .map(value_of)
        .collect();
    let sas = (!sas_values.is_empty()).then(|| round_half_up(mean_ints(sas_values.into_iter())));
    let missing_item_ids = items
        .iter()
        .filter(|item| !scored.contains_key(&item.id))
        .map(|item| item.id)
        .collect();
    RdmParts {
        summative,
        sas,
        missing_item_ids,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_scores_equal_the_exact_fraction() {
        for weight in 1_i32..100 {
            for summative in 0..=100 {
                for sas in 0..=100 {
                    let hundredths = summative * weight + sas * (100 - weight);
                    let mean = (f64::from(summative) * f64::from(weight)
                        + f64::from(sas) * f64::from(100 - weight))
                        / 100.0;
                    assert_eq!(round_half_up(mean), (hundredths + 50) / 100);
                }
            }
        }
    }
}
