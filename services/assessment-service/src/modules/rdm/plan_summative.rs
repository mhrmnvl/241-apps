use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::BuildHasher;

use uuid::Uuid;

use super::domain::{RDM_MAX_MATERIAL_LENGTH, RdmKind};
use crate::shared::grading::{
    SummativeLayout, round_half_up, summative_of, summative_plan_of, to_rdm_item_value,
};
use crate::shared::submission_rows::ScoreSubmissionRecord;
use crate::shared::types::AssessmentType;

pub const COMBINED_SUMMATIVE_NAME: &str = "Sumatif";

#[derive(Debug, Clone, PartialEq)]
pub struct RdmPlanItem {
    pub id: Uuid,
    pub name: String,
    pub assessment_type: AssessmentType,
    pub max_score: f64,
    pub material: Option<String>,
    pub kktp: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummativeSheet<K: Ord> {
    pub item_id: String,
    pub item_ids: Vec<Uuid>,
    pub name: String,
    pub material: Option<String>,
    pub kktp: Option<i32>,
    pub scores: BTreeMap<K, i32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SnapshotRdmInput {
    pub items: Vec<RdmPlanItem>,
    pub score_map: HashMap<Uuid, HashMap<Uuid, f64>>,
    pub type_weights: HashMap<AssessmentType, f64>,
}

pub fn eligible_rdm_items<'a>(
    kind: RdmKind,
    items: &'a [RdmPlanItem],
    summative_types: &[AssessmentType],
    sas_type: AssessmentType,
) -> Vec<&'a RdmPlanItem> {
    let summative_set: HashSet<AssessmentType> = summative_types.iter().copied().collect();
    items
        .iter()
        .filter(|item| match kind {
            RdmKind::Summative => summative_set.contains(&item.assessment_type),
            RdmKind::Sas => item.assessment_type == sas_type,
        })
        .collect()
}

fn summative_type_label(assessment_type: Option<AssessmentType>) -> &'static str {
    match assessment_type {
        Some(AssessmentType::Daily) => "Harian",
        Some(AssessmentType::Assignment) => "Tugas",
        Some(AssessmentType::Practical) => "Praktikum",
        Some(AssessmentType::Midterm) => "ASTS",
        Some(AssessmentType::Final) => "FINAL",
        None => COMBINED_SUMMATIVE_NAME,
    }
}

fn joined_material(items: &[RdmPlanItem]) -> Option<String> {
    let mut seen = HashSet::new();
    let mut parts = Vec::new();
    for item in items {
        let trimmed = item.material.as_deref().map_or("", str::trim);
        if !trimmed.is_empty() && seen.insert(trimmed) {
            parts.push(trimmed);
        }
    }
    if parts.is_empty() {
        return None;
    }
    Some(
        parts
            .join("; ")
            .chars()
            .take(RDM_MAX_MATERIAL_LENGTH)
            .collect(),
    )
}

fn group_scores<K: Ord + Copy, S1: BuildHasher, S2: BuildHasher, S3: BuildHasher>(
    layout: SummativeLayout,
    group: &[RdmPlanItem],
    score_map: &HashMap<Uuid, HashMap<Uuid, f64, S2>, S1>,
    students: &[(K, Uuid)],
    type_weights: &HashMap<AssessmentType, f64, S3>,
) -> BTreeMap<K, i32> {
    let mut scores = BTreeMap::new();
    let count = f64::from(u32::try_from(group.len()).unwrap_or(u32::MAX));
    for &(key, enrollment_id) in students {
        let score_of = |item: &RdmPlanItem| {
            score_map
                .get(&item.id)
                .and_then(|m| m.get(&enrollment_id).copied())
        };
        if group.iter().all(|item| score_of(item).is_none()) {
            continue;
        }
        let value = if layout == SummativeLayout::Combined {
            summative_of(
                group,
                |item| item.assessment_type,
                |item| to_rdm_item_value(score_of(item), item.max_score),
                type_weights,
            )
        } else {
            let total: f64 = group
                .iter()
                .map(|item| f64::from(to_rdm_item_value(score_of(item), item.max_score)))
                .sum();
            (count > 0.0).then(|| round_half_up(total / count))
        };
        if let Some(val) = value {
            scores.insert(key, val);
        }
    }
    scores
}

pub fn summative_sheets<K: Ord + Copy, S1: BuildHasher, S2: BuildHasher, S3: BuildHasher>(
    items: &[RdmPlanItem],
    score_map: &HashMap<Uuid, HashMap<Uuid, f64, S2>, S1>,
    students: &[(K, Uuid)],
    type_weights: &HashMap<AssessmentType, f64, S3>,
) -> Vec<SummativeSheet<K>> {
    let mut filtered: Vec<RdmPlanItem> = items
        .iter()
        .filter(|item| item.max_score > 0.0)
        .cloned()
        .collect();
    filtered.sort_by(|a, b| a.name.cmp(&b.name));
    let plan = summative_plan_of(&filtered, |item| item.assessment_type, type_weights);
    plan.groups
        .into_iter()
        .map(|group| {
            let scores = group_scores(plan.layout, &group.items, score_map, students, type_weights);
            if plan.layout == SummativeLayout::Item
                && let Some(item) = group.items.first()
            {
                return SummativeSheet {
                    item_id: item.id.to_string(),
                    item_ids: vec![item.id],
                    name: item.name.clone(),
                    material: item.material.clone(),
                    kktp: item.kktp,
                    scores,
                };
            }
            SummativeSheet {
                item_id: String::new(),
                item_ids: group.items.iter().map(|i| i.id).collect(),
                name: summative_type_label(group.assessment_type).to_owned(),
                material: joined_material(&group.items),
                kktp: None,
                scores,
            }
        })
        .collect()
}

pub fn snapshot_to_rdm_input(
    snapshot: &ScoreSubmissionRecord,
    live_kktp: &[(Uuid, Option<i32>)],
) -> SnapshotRdmInput {
    let kktp_by_id: HashMap<Uuid, Option<i32>> = live_kktp.iter().copied().collect();
    let mut seen = HashSet::new();
    let mut items = Vec::new();
    let mut score_map: HashMap<Uuid, HashMap<Uuid, f64>> = HashMap::new();
    for row in &snapshot.rows {
        if row.item.is_final_override {
            continue;
        }
        if seen.insert(row.assessment_item_id) {
            items.push(RdmPlanItem {
                id: row.assessment_item_id,
                name: row.item.name.clone(),
                assessment_type: row.item.assessment_type,
                max_score: row.item.max_score,
                material: row.item.material.clone(),
                kktp: kktp_by_id.get(&row.assessment_item_id).copied().flatten(),
            });
        }
        if let Some(score) = row.score {
            score_map
                .entry(row.assessment_item_id)
                .or_default()
                .insert(row.enrollment_id, score);
        }
    }
    let type_weights = snapshot
        .weights
        .iter()
        .map(|w| (w.assessment_type, w.weight))
        .collect();
    SnapshotRdmInput {
        items,
        score_map,
        type_weights,
    }
}
