use std::collections::{HashMap, HashSet};

use service_kit::error::AppError;

use super::super::domain::{
    RDM_MAX_MATERIAL_LENGTH, RDM_MAX_NAME_LENGTH, RdmKind, RdmSetting, same_name,
};
use super::super::plan_select::build_sas_count_error_for_names;
use super::super::repo::RdmItemRow;
use super::super::workbook_reader::{RdmParsedCellValue, RdmWorkbookSheet};
use crate::shared::types::AssessmentType;

pub(super) struct ActiveSheet {
    pub sheet: RdmWorkbookSheet,
    pub resolved_name: String,
}

pub(super) fn collect_active_sheets(sheets: Vec<RdmWorkbookSheet>) -> Vec<ActiveSheet> {
    sheets
        .into_iter()
        .filter(|s| s.rows.iter().any(|r| r.score != RdmParsedCellValue::Empty))
        .map(|sheet| {
            let resolved_name = sheet
                .name
                .as_deref()
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .unwrap_or(&sheet.sheet_name)
                .to_owned();
            ActiveSheet {
                sheet,
                resolved_name,
            }
        })
        .collect()
}

pub(super) fn validate_active_sheets(sheets: &[ActiveSheet]) -> Result<(), AppError> {
    let mut by_key: HashMap<String, Vec<&ActiveSheet>> = HashMap::new();
    for sheet in sheets {
        let key = sheet.resolved_name.trim().to_lowercase();
        by_key.entry(key).or_default().push(sheet);
    }
    for sheet in sheets {
        let key = sheet.resolved_name.trim().to_lowercase();
        if let Some(group) = by_key.get(&key)
            && group.len() > 1
        {
            let names: Vec<&str> = group.iter().map(|s| s.sheet.sheet_name.as_str()).collect();
            return Err(AppError::bad_request("DUPLICATE_NAMES_IN_FILE")
                .with("name", &group[0].resolved_name)
                .with("sheets", names));
        }
    }
    for sheet in sheets {
        if sheet.resolved_name.chars().count() > RDM_MAX_NAME_LENGTH {
            return Err(AppError::bad_request("ASSESSMENT_NAME_TOO_LONG_IN_SHEET")
                .with("sheet", &sheet.sheet.sheet_name)
                .with("max", RDM_MAX_NAME_LENGTH));
        }
        if sheet
            .sheet
            .material
            .as_deref()
            .is_some_and(|m| m.chars().count() > RDM_MAX_MATERIAL_LENGTH)
        {
            return Err(AppError::bad_request("MATERIAL_TOO_LONG_IN_SHEET")
                .with("sheet", &sheet.sheet.sheet_name)
                .with("max", RDM_MAX_MATERIAL_LENGTH));
        }
    }
    Ok(())
}

fn match_one_sheet<'a>(
    kind: RdmKind,
    active: &ActiveSheet,
    all_items: &'a [RdmItemRow],
    sas_items: &[&'a RdmItemRow],
    summative_items: &[&'a RdmItemRow],
) -> Result<Option<&'a RdmItemRow>, AppError> {
    let has_name_clash = all_items
        .iter()
        .any(|i| same_name(&i.name, &active.resolved_name));
    match kind {
        RdmKind::Sas => {
            let sas_item = sas_items.first().copied();
            if sas_item.is_none() && has_name_clash {
                return Err(AppError::conflict("ASSESSMENT_NAME_TAKEN"));
            }
            Ok(sas_item)
        }
        RdmKind::Summative => {
            let hits: Vec<&RdmItemRow> = summative_items
                .iter()
                .copied()
                .filter(|i| same_name(&i.name, &active.resolved_name))
                .collect();
            if hits.len() > 1 {
                return Err(AppError::bad_request("DUPLICATE_ASSESSMENT_NAMES")
                    .with("names", [&active.resolved_name]));
            }
            let hit = hits.first().copied();
            if hit.is_none() && has_name_clash {
                return Err(AppError::conflict("ASSESSMENT_NAME_TAKEN"));
            }
            Ok(hit)
        }
    }
}

pub(super) fn match_existing_items<'a>(
    kind: RdmKind,
    setting: &RdmSetting,
    all_items: &'a [RdmItemRow],
    active_sheets: &[ActiveSheet],
) -> Result<(AssessmentType, HashMap<String, Option<&'a RdmItemRow>>), AppError> {
    let create_type = match kind {
        RdmKind::Sas => setting.sas_type,
        RdmKind::Summative => *setting
            .summative_types
            .first()
            .ok_or_else(|| AppError::bad_request("SUMMATIVE_TYPE_NOT_CONFIGURED"))?,
    };
    let summative_set: HashSet<AssessmentType> = setting.summative_types.iter().copied().collect();
    let mut sas_items = Vec::new();
    let mut summative_items = Vec::new();
    for item in all_items {
        let item_type = item.assessment_type()?;
        if item_type == setting.sas_type {
            sas_items.push(item);
        }
        if summative_set.contains(&item_type) {
            summative_items.push(item);
        }
    }
    if kind == RdmKind::Sas && sas_items.len() > 1 {
        let names: Vec<&str> = sas_items.iter().map(|i| i.name.as_str()).collect();
        return Err(build_sas_count_error_for_names(setting.sas_type, &names));
    }

    let mut matched_by_sheet = HashMap::new();
    for active in active_sheets {
        let matched = match_one_sheet(kind, active, all_items, &sas_items, &summative_items)?;
        matched_by_sheet.insert(active.sheet.sheet_name.clone(), matched);
    }
    Ok((create_type, matched_by_sheet))
}
