use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use super::domain::{RDM_COMPONENT_NAME_MAX_LENGTH, RDM_MAX_SUMATIF_SHEETS, RdmKind};
use super::plan_sumatif::RdmPlanItem;
use crate::shared::types::AssessmentType;

pub(super) fn build_sas_count_error_for_names(
    sas_type: AssessmentType,
    item_names: &[&str],
) -> AppError {
    let mut names = item_names.to_vec();
    names.sort_unstable();
    let label = if names.is_empty() {
        "-".to_owned()
    } else {
        names.join(", ")
    };
    AppError::bad_request(format!(
        "Template SAS membutuhkan tepat satu penilaian jenis {}; ditemukan {}: {label}",
        sas_type.as_str(),
        item_names.len()
    ))
}

fn build_sas_count_error(sas_type: AssessmentType, items: &[&RdmPlanItem]) -> AppError {
    let names: Vec<&str> = items.iter().map(|item| item.name.as_str()).collect();
    build_sas_count_error_for_names(sas_type, &names)
}

pub(super) fn assert_rdm_name_lengths<'a>(
    names: impl IntoIterator<Item = &'a str>,
) -> Result<(), AppError> {
    let too_long: Vec<&str> = names
        .into_iter()
        .map(str::trim)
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

fn assert_unique_selection_names(items: &[&RdmPlanItem]) -> Result<(), AppError> {
    let mut groups: HashMap<String, usize> = HashMap::new();
    for item in items {
        *groups.entry(item.name.trim().to_lowercase()).or_insert(0) += 1;
    }
    let mut duplicates = Vec::new();
    for item in items {
        let trimmed = item.name.trim();
        if groups.get(&trimmed.to_lowercase()).is_some_and(|&c| c > 1)
            && !duplicates.contains(&trimmed)
        {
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
    all_items: &'a [RdmPlanItem],
    eligible_items: &[&'a RdmPlanItem],
    requested_ids: &[Uuid],
) -> Result<Vec<&'a RdmPlanItem>, AppError> {
    let mut unique_ids = Vec::new();
    let mut seen = HashSet::new();
    for &id in requested_ids {
        if seen.insert(id) {
            unique_ids.push(id);
        }
    }
    let all_by_id: HashMap<Uuid, &RdmPlanItem> = all_items.iter().map(|i| (i.id, i)).collect();
    let elig_by_id: HashMap<Uuid, &RdmPlanItem> =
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

pub(super) fn select_items<'a>(
    kind: RdmKind,
    sas_type: AssessmentType,
    all_items: &'a [RdmPlanItem],
    eligible: &[&'a RdmPlanItem],
    requested_ids: Option<&[Uuid]>,
) -> Result<Vec<&'a RdmPlanItem>, AppError> {
    let mut selected = match requested_ids {
        Some(ids) if !ids.is_empty() => pick_requested_items(all_items, eligible, ids)?,
        _ => eligible.to_vec(),
    };
    selected.sort_by(|a, b| a.name.cmp(&b.name));
    match kind {
        RdmKind::Sas if selected.len() != 1 => {
            return Err(build_sas_count_error(sas_type, &selected));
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
    assert_rdm_name_lengths(selected.iter().map(|i| i.name.as_str()))?;
    Ok(selected)
}
