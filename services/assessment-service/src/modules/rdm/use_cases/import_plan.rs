use std::collections::HashMap;

use uuid::Uuid;

use super::super::domain::{RDM_DEFAULT_MAX_SCORE, RosterStudent, StudentMatchRow, match_students};
use super::super::dtos::{RdmImportAction, RdmImportRowIssueDto, RdmImportSheetPreviewDto};
use super::super::repo::{RdmImportCreatePlan, RdmImportUpdatePlan, RdmItemRow};
use super::super::workbook_reader::RdmParsedCellValue;
use super::import_match::ActiveSheet;
use super::import_scores::{SheetScoreSummary, collect_sheet_scores};
use crate::shared::types::AssessmentType;

pub(super) struct SheetPlanOutputs {
    pub sheet_previews: Vec<RdmImportSheetPreviewDto>,
    pub unmatched_rows: Vec<RdmImportRowIssueDto>,
    pub invalid_values: Vec<RdmImportRowIssueDto>,
    pub creates: Vec<RdmImportCreatePlan>,
    pub updates: Vec<RdmImportUpdatePlan>,
}

fn push_sheet_mutation(
    active: &ActiveSheet,
    existing: Option<&RdmItemRow>,
    create_type: AssessmentType,
    summary: SheetScoreSummary,
    out: &mut SheetPlanOutputs,
) {
    let sheet = &active.sheet;
    let scores = summary.scores;
    let valid_kktp = match sheet.kktp {
        RdmParsedCellValue::Valid(val) => Some(val),
        _ => None,
    };
    if let Some(item) = existing {
        let material_update = sheet
            .material
            .as_ref()
            .filter(|m| Some(m.as_str()) != item.material.as_deref())
            .cloned();
        let kktp_update = valid_kktp.filter(|&k| Some(k) != item.kktp);
        if material_update.is_some() || kktp_update.is_some() || !scores.is_empty() {
            out.updates.push(RdmImportUpdatePlan {
                item_id: item.id,
                sheet_name: sheet.sheet_name.clone(),
                material: material_update,
                kktp: kktp_update,
                scores,
                score_rows: summary.score_rows,
            });
        }
    } else {
        out.creates.push(RdmImportCreatePlan {
            name: active.resolved_name.clone(),
            assessment_type: create_type,
            material: sheet.material.clone(),
            kktp: valid_kktp,
            scores,
        });
    }
}

fn push_sheet_preview(
    active: &ActiveSheet,
    existing: Option<&RdmItemRow>,
    scores_to_write: usize,
    unchanged: usize,
    out: &mut SheetPlanOutputs,
) {
    let sheet = &active.sheet;
    let material = sheet
        .material
        .as_deref()
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .map(str::to_owned)
        .or_else(|| existing.and_then(|e| e.material.clone()));
    let action = if existing.is_some() {
        RdmImportAction::Update
    } else {
        RdmImportAction::Create
    };
    out.sheet_previews.push(RdmImportSheetPreviewDto {
        sheet_name: sheet.sheet_name.clone(),
        name: existing.map_or_else(|| active.resolved_name.clone(), |e| e.name.clone()),
        material,
        action,
        item_id: existing.map(|e| e.id),
        scores_to_write,
        unchanged,
    });
}

fn process_one_sheet(
    active: &ActiveSheet,
    existing: Option<&RdmItemRow>,
    create_type: AssessmentType,
    roster: &[RosterStudent],
    score_map: &HashMap<Uuid, HashMap<Uuid, f64>>,
    out: &mut SheetPlanOutputs,
) {
    let sheet = &active.sheet;
    if sheet.kktp == RdmParsedCellValue::Invalid {
        out.invalid_values.push(RdmImportRowIssueDto {
            sheet_name: sheet.sheet_name.clone(),
            row: 5,
        });
    }
    let match_rows: Vec<StudentMatchRow> = sheet
        .rows
        .iter()
        .map(|r| StudentMatchRow {
            row: r.row,
            nis: r.nis.clone(),
            nisn: r.nisn.clone(),
        })
        .collect();
    let match_res = match_students(&match_rows, roster);
    let mut non_matched = match_res.unmatched_rows;
    non_matched.extend(match_res.ambiguous_rows);
    non_matched.sort_unstable();
    for row in non_matched {
        out.unmatched_rows.push(RdmImportRowIssueDto {
            sheet_name: sheet.sheet_name.clone(),
            row,
        });
    }

    let max_score = existing.map_or(RDM_DEFAULT_MAX_SCORE, |item| item.max_score);
    let existing_scores = existing.and_then(|item| score_map.get(&item.id));
    let summary = collect_sheet_scores(
        &sheet.sheet_name,
        &sheet.rows,
        &match_res.matched,
        existing_scores,
        max_score,
        &mut out.invalid_values,
    );
    if !summary.has_valid_score {
        return;
    }

    push_sheet_preview(
        active,
        existing,
        summary.scores.len(),
        summary.unchanged,
        out,
    );
    push_sheet_mutation(active, existing, create_type, summary, out);
}

pub(super) fn build_sheet_plans(
    active_sheets: &[ActiveSheet],
    matched_by_sheet: &HashMap<String, Option<&RdmItemRow>>,
    create_type: AssessmentType,
    roster: &[RosterStudent],
    score_map: &HashMap<Uuid, HashMap<Uuid, f64>>,
) -> SheetPlanOutputs {
    let mut out = SheetPlanOutputs {
        sheet_previews: Vec::new(),
        unmatched_rows: Vec::new(),
        invalid_values: Vec::new(),
        creates: Vec::new(),
        updates: Vec::new(),
    };
    for active in active_sheets {
        let existing = matched_by_sheet
            .get(&active.sheet.sheet_name)
            .copied()
            .flatten();
        process_one_sheet(active, existing, create_type, roster, score_map, &mut out);
    }
    out
}
