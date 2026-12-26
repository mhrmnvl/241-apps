use std::collections::HashMap;
use std::hash::BuildHasher;

use super::grading_rdm::{len_f64, mean_ints, round_half_up};
use crate::shared::types::AssessmentType;

pub const SUMMATIVE_TYPE_ORDER: [AssessmentType; 4] = [
    AssessmentType::Daily,
    AssessmentType::Assignment,
    AssessmentType::Practical,
    AssessmentType::Midterm,
];

const TYPE_WEIGHT_MARKERS: [AssessmentType; 3] = [
    AssessmentType::Assignment,
    AssessmentType::Practical,
    AssessmentType::Midterm,
];

const WEIGHT_EQ_EPSILON: f64 = 1e-9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SummativeLayout {
    Item,
    Type,
    Combined,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummativeGroup<T> {
    pub assessment_type: Option<AssessmentType>,
    pub items: Vec<T>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummativePlan<T> {
    pub layout: SummativeLayout,
    pub groups: Vec<SummativeGroup<T>>,
}

pub fn is_type_weighted<S: BuildHasher>(type_weights: &HashMap<AssessmentType, f64, S>) -> bool {
    TYPE_WEIGHT_MARKERS
        .iter()
        .any(|assessment_type| type_weights.contains_key(assessment_type))
}

fn per_item_plan<T: Clone>(
    list: &[T],
    type_of: &impl Fn(&T) -> AssessmentType,
) -> SummativePlan<T> {
    SummativePlan {
        layout: SummativeLayout::Item,
        groups: list
            .iter()
            .map(|item| SummativeGroup {
                assessment_type: Some(type_of(item)),
                items: vec![item.clone()],
            })
            .collect(),
    }
}

fn group_positive_types<T: Clone, S: BuildHasher>(
    summative: &[T],
    type_of: &impl Fn(&T) -> AssessmentType,
    type_weights: &HashMap<AssessmentType, f64, S>,
) -> Vec<(AssessmentType, f64, Vec<T>)> {
    SUMMATIVE_TYPE_ORDER
        .into_iter()
        .filter_map(|t| {
            let weight = type_weights.get(&t).copied().unwrap_or(0.0);
            if weight <= 0.0 {
                return None;
            }
            let list: Vec<T> = summative
                .iter()
                .filter(|item| type_of(item) == t)
                .cloned()
                .collect();
            (!list.is_empty()).then_some((t, weight, list))
        })
        .collect()
}

pub fn summative_plan_of<T: Clone, S: BuildHasher>(
    items: &[T],
    type_of: impl Fn(&T) -> AssessmentType,
    type_weights: &HashMap<AssessmentType, f64, S>,
) -> SummativePlan<T> {
    let summative: Vec<T> = items
        .iter()
        .filter(|item| type_of(item) != AssessmentType::Final)
        .cloned()
        .collect();
    if !is_type_weighted(type_weights) {
        return per_item_plan(&summative, &type_of);
    }
    let typed = group_positive_types(&summative, &type_of, type_weights);
    let Some((_, first_w, first_items)) = typed.first() else {
        return per_item_plan(&[], &type_of);
    };
    let first_n = len_f64(first_items.len());
    if typed.iter().all(|(_, w, list)| {
        (w * first_n - first_w * len_f64(list.len())).abs() <= WEIGHT_EQ_EPSILON
    }) {
        let active: Vec<T> = summative
            .into_iter()
            .filter(|item| type_weights.get(&type_of(item)).copied().unwrap_or(0.0) > 0.0)
            .collect();
        return per_item_plan(&active, &type_of);
    }
    if typed
        .iter()
        .all(|(_, w, _)| (w - first_w).abs() <= WEIGHT_EQ_EPSILON)
    {
        return SummativePlan {
            layout: SummativeLayout::Type,
            groups: typed
                .into_iter()
                .map(|(t, _, list)| SummativeGroup {
                    assessment_type: Some(t),
                    items: list,
                })
                .collect(),
        };
    }
    SummativePlan {
        layout: SummativeLayout::Combined,
        groups: vec![SummativeGroup {
            assessment_type: None,
            items: typed.into_iter().flat_map(|(_, _, list)| list).collect(),
        }],
    }
}

pub fn summative_of<T: Clone, S: BuildHasher>(
    items: &[T],
    type_of: impl Fn(&T) -> AssessmentType,
    value_of: impl Fn(&T) -> i32,
    type_weights: &HashMap<AssessmentType, f64, S>,
) -> Option<i32> {
    let plan = summative_plan_of(items, &type_of, type_weights);
    if plan.groups.is_empty() {
        return None;
    }
    if plan.layout != SummativeLayout::Combined {
        let group_scores: Vec<i32> = plan
            .groups
            .iter()
            .map(|group| round_half_up(mean_ints(group.items.iter().map(&value_of))))
            .collect();
        return Some(round_half_up(mean_ints(group_scores.into_iter())));
    }
    let mut weighted = 0.0;
    let mut total_weight = 0.0;
    for t in SUMMATIVE_TYPE_ORDER {
        let vals: Vec<i32> = plan.groups[0]
            .items
            .iter()
            .filter(|item| type_of(item) == t)
            .map(&value_of)
            .collect();
        if vals.is_empty() {
            continue;
        }
        let weight = type_weights.get(&t).copied().unwrap_or(0.0);
        weighted += mean_ints(vals.into_iter()) * weight;
        total_weight += weight;
    }
    (total_weight > 0.0).then(|| round_half_up(weighted / total_weight))
}
