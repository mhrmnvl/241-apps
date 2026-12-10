use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{
    RDM_COMPONENT_NAME_MAX_LENGTH, RDM_MAX_SUMATIF_SHEETS, RdmKind, RdmSetting,
};
use super::super::dtos::RdmItemRefDto;
use super::super::repo::RdmItemRow;
use super::helpers::build_sas_count_error;
use crate::shared::types::AssessmentType;

fn assert_rdm_name_lengths(items: &[&RdmItemRow]) -> Result<(), AppError> {
    let too_long: Vec<&str> = items
        .iter()
        .map(|item| item.name.trim())
        .filter(|name| name.chars().count() > RDM_COMPONENT_NAME_MAX_LENGTH)
        .collect();
    if !too_long.is_empty() {
        return Err(AppError::bad_request(format!(
            "Nama penilaian untuk RDM maksimal {RDM_COMPONENT_NAME_MAX_LENGTH} karakter: {}",
            too_long.join(", ")
        )));
    }
    Ok(())
}

fn assert_unique_selection_names(items: &[&RdmItemRow]) -> Result<(), AppError> {
    let mut groups: HashMap<String, Vec<&str>> = HashMap::new();
    for item in items {
        let trimmed = item.name.trim();
        groups
            .entry(trimmed.to_lowercase())
            .or_default()
            .push(trimmed);
    }
    let mut duplicates = Vec::new();
    for item in items {
        let trimmed = item.name.trim();
        let key = trimmed.to_lowercase();
        if groups.get(&key).is_some_and(|g| g.len() > 1) && !duplicates.contains(&trimmed) {
            duplicates.push(trimmed);
        }
    }
    if !duplicates.is_empty() {
        return Err(AppError::bad_request(format!(
            "Nama penilaian ganda: {}",
            duplicates.join(", ")
        )));
    }
    Ok(())
}

fn pick_requested_items<'a>(
    all_items: &'a [RdmItemRow],
    eligible_items: &[&'a RdmItemRow],
    requested_ids: &[Uuid],
) -> Result<Vec<&'a RdmItemRow>, AppError> {
    let mut unique_ids = Vec::new();
    let mut seen = HashSet::new();
    for &id in requested_ids {
        if seen.insert(id) {
            unique_ids.push(id);
        }
    }
    let all_by_id: HashMap<Uuid, &RdmItemRow> = all_items.iter().map(|i| (i.id, i)).collect();
    let elig_by_id: HashMap<Uuid, &RdmItemRow> =
        eligible_items.iter().map(|&i| (i.id, i)).collect();
    let invalid: Vec<String> = unique_ids
        .iter()
        .filter(|id| !elig_by_id.contains_key(id))
        .map(|id| {
            all_by_id
                .get(id)
                .map_or_else(|| id.to_string(), |i| i.name.clone())
        })
        .collect();
    if !invalid.is_empty() {
        return Err(AppError::bad_request(format!(
            "Penilaian tidak dapat dikirim ke template ini: {}",
            invalid.join(", ")
        )));
    }
    Ok(unique_ids
        .iter()
        .filter_map(|id| elig_by_id.get(id).copied())
        .collect())
}

pub(super) fn select_fill_items<'a>(
    kind: RdmKind,
    setting: &RdmSetting,
    all_items: &'a [RdmItemRow],
    requested_ids: Option<&[Uuid]>,
) -> Result<(Vec<&'a RdmItemRow>, Vec<RdmItemRefDto>), AppError> {
    let sumatif_set: HashSet<AssessmentType> = setting.sumatif_types.iter().copied().collect();
    let mut eligible = Vec::new();
    for item in all_items {
        let item_type = item.assessment_type()?;
        let ok = match kind {
            RdmKind::Sumatif => sumatif_set.contains(&item_type),
            RdmKind::Sas => item_type == setting.sas_type,
        };
        if ok {
            eligible.push(item);
        }
    }

    let mut selected = match requested_ids {
        Some(ids) if !ids.is_empty() => pick_requested_items(all_items, &eligible, ids)?,
        _ => eligible.clone(),
    };
    selected.sort_by(|a, b| a.name.cmp(&b.name));

    match kind {
        RdmKind::Sas if selected.len() != 1 => {
            return Err(build_sas_count_error(setting.sas_type, &selected));
        }
        RdmKind::Sumatif if selected.is_empty() => {
            return Err(AppError::bad_request(
                "Tidak ada penilaian yang dapat dikirim ke template Sumatif ini",
            ));
        }
        RdmKind::Sumatif if selected.len() > RDM_MAX_SUMATIF_SHEETS => {
            return Err(AppError::bad_request(format!(
                "Maksimal {RDM_MAX_SUMATIF_SHEETS} penilaian per file RDM"
            )));
        }
        _ => {}
    }
    assert_unique_selection_names(&selected)?;
    assert_rdm_name_lengths(&selected)?;

    let selected_ids: HashSet<Uuid> = selected.iter().map(|i| i.id).collect();
    let mut items_not_sent: Vec<RdmItemRefDto> = eligible
        .iter()
        .filter(|i| !selected_ids.contains(&i.id))
        .map(|i| RdmItemRefDto {
            id: i.id,
            name: i.name.clone(),
        })
        .collect();
    items_not_sent.sort_by(|a, b| a.name.cmp(&b.name));
    Ok((selected, items_not_sent))
}
