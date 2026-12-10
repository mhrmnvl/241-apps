use std::collections::{BTreeMap, HashMap, HashSet};

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{RDM_MAX_SUMATIF_SHEETS, RdmKind, RosterStudent, to_rdm_value};
use super::super::domain_naming::build_workbook_file_name;
use super::super::repo::{self, RdmItemRow};
use super::super::workbook_builder::{
    BuildRdmWorkbookInput, RdmWorkbookSheetInput, RdmWorkbookStudent, build_rdm_workbook,
};
use super::helpers::{assert_teaches, load_active_roster, resolve_assignment_meta};
use crate::shared::types::AssessmentType;
use crate::state::AssessmentState;

pub(crate) struct DownloadRdmWorkbookResult {
    pub bytes: Vec<u8>,
    pub file_name: String,
    pub items_not_included: usize,
}

fn filter_eligible_items(
    all_items: Vec<RdmItemRow>,
    kind: RdmKind,
    sumatif_set: &HashSet<AssessmentType>,
    sas_type: AssessmentType,
) -> Result<Vec<RdmItemRow>, AppError> {
    let mut eligible = Vec::new();
    for item in all_items {
        let item_type = item.assessment_type()?;
        let matches = match kind {
            RdmKind::Sumatif => sumatif_set.contains(&item_type),
            RdmKind::Sas => item_type == sas_type,
        };
        if matches {
            eligible.push(item);
        }
    }
    eligible.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(eligible)
}

fn build_workbook_sheets(
    included: &[RdmItemRow],
    roster: &[RosterStudent],
    score_map: &HashMap<Uuid, HashMap<Uuid, f64>>,
) -> Vec<RdmWorkbookSheetInput> {
    included
        .iter()
        .map(|item| {
            let item_scores = score_map.get(&item.id);
            let mut sheet_scores = BTreeMap::new();
            for (idx, student) in roster.iter().enumerate() {
                if let Some(&raw) = item_scores.and_then(|m| m.get(&student.enrollment_id)) {
                    sheet_scores.insert(idx, to_rdm_value(raw, item.max_score));
                }
            }
            RdmWorkbookSheetInput {
                name: item.name.clone(),
                material: item.material.clone(),
                kktp: item.kktp,
                scores: sheet_scores,
            }
        })
        .collect()
}

pub(crate) async fn execute(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    teaching_assignment_id: Uuid,
    kind: RdmKind,
) -> Result<DownloadRdmWorkbookResult, AppError> {
    assert_teaches(state, user, teaching_assignment_id).await?;
    let setting = repo::get_setting(&state.pool).await?;
    let all_items = repo::find_items_by_assignment(&state.pool, teaching_assignment_id).await?;
    let sumatif_set: HashSet<AssessmentType> = setting.sumatif_types.iter().copied().collect();
    let eligible = filter_eligible_items(all_items, kind, &sumatif_set, setting.sas_type)?;

    let max_sheets = match kind {
        RdmKind::Sas => 1,
        RdmKind::Sumatif => RDM_MAX_SUMATIF_SHEETS,
    };
    let items_not_included = eligible.len().saturating_sub(max_sheets);
    let included = &eligible[..eligible.len().min(max_sheets)];

    let meta = resolve_assignment_meta(state, teaching_assignment_id).await?;
    let mut roster = load_active_roster(state, meta.classroom_id, meta.semester_id).await?;
    roster.sort_by(|a, b| a.name.cmp(&b.name));

    let item_ids: Vec<Uuid> = included.iter().map(|item| item.id).collect();
    let enrollment_ids: Vec<Uuid> = roster.iter().map(|s| s.enrollment_id).collect();
    let score_map = repo::find_scores_for_items(&state.pool, &item_ids, &enrollment_ids).await?;
    let sheets = build_workbook_sheets(included, &roster, &score_map);

    let students = roster
        .into_iter()
        .map(|s| RdmWorkbookStudent {
            nis: s.nis,
            nisn: s.nisn,
            name: s.name,
        })
        .collect();
    let bytes = build_rdm_workbook(&BuildRdmWorkbookInput {
        kind,
        class_subject: format!("{}/{}", meta.classroom_code, meta.subject_name),
        students,
        sheets,
    })?;

    Ok(DownloadRdmWorkbookResult {
        bytes,
        file_name: build_workbook_file_name(kind, &meta.classroom_code, &meta.subject_name),
        items_not_included,
    })
}
