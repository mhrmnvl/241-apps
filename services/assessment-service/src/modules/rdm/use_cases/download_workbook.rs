use std::collections::{BTreeMap, HashMap};

use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use uuid::Uuid;

use super::super::domain::{RDM_MAX_SUMMATIVE_SHEETS, RdmKind, RosterStudent, to_rdm_value};
use super::super::domain_naming::build_workbook_file_name;
use super::super::plan_sheets::{RdmPlanItem, eligible_rdm_items, summative_sheets};
use super::super::repo;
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

fn build_per_item_sheets(
    eligible: &[RdmPlanItem],
    roster: &[RosterStudent],
    score_map: &HashMap<Uuid, HashMap<Uuid, f64>>,
) -> Vec<RdmWorkbookSheetInput> {
    eligible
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

fn build_workbook_sheets(
    eligible: &[RdmPlanItem],
    roster: &[RosterStudent],
    score_map: &HashMap<Uuid, HashMap<Uuid, f64>>,
    type_weights: Option<&HashMap<AssessmentType, f64>>,
) -> Vec<RdmWorkbookSheetInput> {
    if let Some(tw) = type_weights {
        let students: Vec<(usize, Uuid)> = roster
            .iter()
            .enumerate()
            .map(|(idx, s)| (idx, s.enrollment_id))
            .collect();
        return summative_sheets(eligible, score_map, &students, tw)
            .into_iter()
            .map(|sheet| RdmWorkbookSheetInput {
                name: sheet.name,
                material: sheet.material,
                kktp: sheet.kktp,
                scores: sheet.scores,
            })
            .collect();
    }
    build_per_item_sheets(eligible, roster, score_map)
}

async fn load_eligible_sorted(
    state: &AssessmentState,
    teaching_assignment_id: Uuid,
    kind: RdmKind,
) -> Result<(Vec<RdmPlanItem>, Option<HashMap<AssessmentType, f64>>), AppError> {
    let (setting, raw_items) = tokio::try_join!(
        repo::get_setting(&state.pool),
        repo::find_items_by_assignment(&state.pool, teaching_assignment_id),
    )?;
    let all_items: Vec<RdmPlanItem> = raw_items
        .into_iter()
        .map(repo::RdmItemRow::into_plan_item)
        .collect::<Result<Vec<_>, _>>()?;
    let mut eligible: Vec<RdmPlanItem> =
        eligible_rdm_items(kind, &all_items, &setting.summative_types, setting.sas_type)
            .into_iter()
            .cloned()
            .collect();
    eligible.sort_by(|a, b| a.name.cmp(&b.name));
    let type_weights = if kind == RdmKind::Summative {
        repo::type_weighted_summative(&state.pool, teaching_assignment_id).await?
    } else {
        None
    };
    Ok((eligible, type_weights))
}

pub(crate) async fn execute(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    teaching_assignment_id: Uuid,
    kind: RdmKind,
) -> Result<DownloadRdmWorkbookResult, AppError> {
    assert_teaches(state, user, teaching_assignment_id).await?;
    let (eligible, type_weights) =
        load_eligible_sorted(state, teaching_assignment_id, kind).await?;
    let meta = resolve_assignment_meta(state, teaching_assignment_id).await?;
    let mut roster = load_active_roster(state, meta.classroom_id, meta.semester_id).await?;
    roster.sort_by(|a, b| a.name.cmp(&b.name));
    let item_ids: Vec<Uuid> = eligible.iter().map(|i| i.id).collect();
    let enrollment_ids: Vec<Uuid> = roster.iter().map(|s| s.enrollment_id).collect();
    let score_map = repo::find_scores_for_items(&state.pool, &item_ids, &enrollment_ids).await?;
    let mut all_sheets =
        build_workbook_sheets(&eligible, &roster, &score_map, type_weights.as_ref());
    let max_sheets = match kind {
        RdmKind::Sas => 1,
        RdmKind::Summative => RDM_MAX_SUMMATIVE_SHEETS,
    };
    let items_not_included = all_sheets.len().saturating_sub(max_sheets);
    all_sheets.truncate(max_sheets);
    let students = roster
        .into_iter()
        .map(|s| RdmWorkbookStudent {
            nis: s.nis,
            nisn: s.nisn,
            name: s.name,
        })
        .collect();
    let summative_sheets = type_weights.as_ref().map(|_| all_sheets.len().max(1));
    let bytes = build_rdm_workbook(&BuildRdmWorkbookInput {
        kind,
        class_subject: format!("{}/{}", meta.classroom_code, meta.subject_name),
        students,
        sheets: all_sheets,
        summative_sheets,
    })?;
    Ok(DownloadRdmWorkbookResult {
        bytes,
        file_name: build_workbook_file_name(kind, &meta.classroom_code, &meta.subject_name),
        items_not_included,
    })
}
