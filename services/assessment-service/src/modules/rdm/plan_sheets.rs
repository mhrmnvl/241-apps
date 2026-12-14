use std::collections::{BTreeMap, HashMap};

use platform_core::error::AppError;
use uuid::Uuid;

use super::domain::{RDM_MAX_SUMATIF_SHEETS, RdmKind, to_rdm_value};
use super::plan_select::{assert_rdm_name_lengths, select_items};
pub use super::plan_sumatif::{
    COMBINED_SUMATIF_NAME, RdmPlanItem, SnapshotRdmInput, SumatifSheet, eligible_rdm_items,
    snapshot_to_rdm_input, sumatif_sheets,
};
use super::xml_patch::RdmSheetPatch;
use crate::shared::types::AssessmentType;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedRdmSheet {
    pub sheet_name: String,
    pub item_id: String,
    pub item_ids: Vec<Uuid>,
    pub name: String,
    pub material: Option<String>,
    pub kktp: Option<i32>,
    pub scores: BTreeMap<u32, i32>,
}

impl PlannedRdmSheet {
    pub(super) fn into_sheet_patch(self) -> RdmSheetPatch {
        RdmSheetPatch {
            sheet_name: self.sheet_name,
            name: self.name,
            material: self.material,
            kktp: self.kktp,
            scores: self.scores,
        }
    }
}

pub struct PlanRdmSheetsInput<'a> {
    pub kind: RdmKind,
    pub items: &'a [RdmPlanItem],
    pub sumatif_types: &'a [AssessmentType],
    pub sas_type: AssessmentType,
    pub score_map: &'a HashMap<Uuid, HashMap<Uuid, f64>>,
    pub students: &'a [(u32, Uuid)],
    pub type_weights: Option<&'a HashMap<AssessmentType, f64>>,
    pub template_sheet_count: usize,
    pub item_ids: Option<&'a [Uuid]>,
    pub fallback_kktp: Option<i32>,
}

fn plan_type_weighted(
    input: &PlanRdmSheetsInput<'_>,
    eligible: &[&RdmPlanItem],
    type_weights: &HashMap<AssessmentType, f64>,
) -> Result<Vec<PlannedRdmSheet>, AppError> {
    if eligible.is_empty() {
        return Err(AppError::bad_request(
            "Tidak ada penilaian yang dapat dikirim ke template Sumatif ini",
        ));
    }
    let cloned: Vec<RdmPlanItem> = eligible.iter().map(|&i| i.clone()).collect();
    let sheets: Vec<PlannedRdmSheet> =
        sumatif_sheets(&cloned, input.score_map, input.students, type_weights)
            .into_iter()
            .enumerate()
            .map(|(idx, sheet)| PlannedRdmSheet {
                sheet_name: format!("SUM {}", idx + 1),
                item_id: sheet.item_id,
                item_ids: sheet.item_ids,
                name: sheet.name,
                material: sheet.material,
                kktp: sheet.kktp,
                scores: sheet.scores,
            })
            .collect();
    if sheets.len() > RDM_MAX_SUMATIF_SHEETS {
        return Err(AppError::bad_request(format!(
            "Maksimal {RDM_MAX_SUMATIF_SHEETS} penilaian per file RDM"
        )));
    }
    if input.template_sheet_count != sheets.len() {
        let names: Vec<&str> = sheets.iter().map(|s| s.name.as_str()).collect();
        return Err(AppError::bad_request(format!(
            "Mapel ini memakai Rincian Sumatif, jadi Sumatif dikirim sebagai {} nilai ({}). \
             Atur jumlah Sumatif di RDM menjadi {}, lalu unduh ulang templatenya.",
            sheets.len(),
            names.join(", "),
            sheets.len()
        )));
    }
    assert_rdm_name_lengths(sheets.iter().map(|s| s.name.as_str()))?;
    Ok(sheets)
}

fn plan_per_item(
    input: &PlanRdmSheetsInput<'_>,
    eligible: &[&RdmPlanItem],
) -> Result<Vec<PlannedRdmSheet>, AppError> {
    let selected = select_items(
        input.kind,
        input.sas_type,
        input.items,
        eligible,
        input.item_ids,
    )?;
    Ok(selected
        .into_iter()
        .enumerate()
        .map(|(idx, item)| {
            let item_scores = input.score_map.get(&item.id);
            let mut scores = BTreeMap::new();
            for &(row_num, enr_id) in input.students {
                if let Some(&raw) = item_scores.and_then(|m| m.get(&enr_id)) {
                    scores.insert(row_num, to_rdm_value(raw, item.max_score));
                }
            }
            PlannedRdmSheet {
                sheet_name: match input.kind {
                    RdmKind::Sas => "SAS 1".to_owned(),
                    RdmKind::Sumatif => format!("SUM {}", idx + 1),
                },
                item_id: item.id.to_string(),
                item_ids: vec![item.id],
                name: item.name.clone(),
                material: item.material.clone(),
                kktp: item.kktp,
                scores,
            }
        })
        .collect())
}

pub fn plan_rdm_sheets(input: &PlanRdmSheetsInput<'_>) -> Result<Vec<PlannedRdmSheet>, AppError> {
    let eligible = eligible_rdm_items(input.kind, input.items, input.sumatif_types, input.sas_type);
    let sheets = match (input.kind, input.type_weights) {
        (RdmKind::Sumatif, Some(tw)) => plan_type_weighted(input, &eligible, tw)?,
        _ => plan_per_item(input, &eligible)?,
    };
    Ok(sheets
        .into_iter()
        .map(|mut sheet| {
            let has_mat = sheet
                .material
                .as_deref()
                .is_some_and(|m| !m.trim().is_empty());
            if !has_mat {
                sheet.material = Some(sheet.name.clone());
            }
            sheet.kktp = sheet.kktp.or(input.fallback_kktp);
            sheet
        })
        .collect())
}
