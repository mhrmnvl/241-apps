use std::collections::{BTreeMap, HashMap};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{
    RDM_MAX_UNCOMPRESSED_BYTES, RdmKind, detect_rdm_kind, match_students, to_rdm_value,
};
use super::super::domain_naming::{build_class_subject_warning, build_filled_file_name};
use super::super::dtos::{RdmFillResponseDto, RdmFillSheetSummaryDto, RdmFillSummaryDto};
use super::super::repo::{self, RdmItemRow};
use super::super::xml_patch::RdmSheetPatch;
use super::super::zip_patcher::{patch_rdm_template, read_rdm_template_rows};
use super::fill_selection::select_fill_items;
use super::helpers::{assert_teaches, load_active_roster, resolve_assignment_meta};
use crate::state::AssessmentState;

pub(crate) struct FillRdmTemplateInput {
    pub teaching_assignment_id: Uuid,
    pub file_bytes: Vec<u8>,
    pub original_file_name: String,
    pub item_ids: Option<Vec<Uuid>>,
}

fn build_patches(
    kind: RdmKind,
    selected: &[&RdmItemRow],
    matched: &BTreeMap<u32, Uuid>,
    score_map: &HashMap<Uuid, HashMap<Uuid, f64>>,
) -> (Vec<RdmSheetPatch>, Vec<RdmFillSheetSummaryDto>) {
    let mut patches = Vec::with_capacity(selected.len());
    let mut summaries = Vec::with_capacity(selected.len());
    for (idx, item) in selected.iter().enumerate() {
        let sheet_name = match kind {
            RdmKind::Sas => "SAS 1".to_owned(),
            RdmKind::Sumatif => format!("SUM {}", idx + 1),
        };
        let item_scores = score_map.get(&item.id);
        let mut sheet_scores = BTreeMap::new();
        for (&row_num, &enr_id) in matched {
            if let Some(&raw) = item_scores.and_then(|m| m.get(&enr_id)) {
                sheet_scores.insert(row_num, to_rdm_value(raw, item.max_score));
            }
        }
        summaries.push(RdmFillSheetSummaryDto {
            sheet_name: sheet_name.clone(),
            item_id: item.id,
            item_name: item.name.clone(),
            written: sheet_scores.len(),
        });
        patches.push(RdmSheetPatch {
            sheet_name,
            name: item.name.clone(),
            material: item.material.clone(),
            kktp: item.kktp,
            scores: sheet_scores,
        });
    }
    (patches, summaries)
}

pub(crate) async fn execute(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    input: FillRdmTemplateInput,
) -> Result<RdmFillResponseDto, AppError> {
    assert_teaches(state, user, input.teaching_assignment_id).await?;
    let template = read_rdm_template_rows(&input.file_bytes, RDM_MAX_UNCOMPRESSED_BYTES)?;
    let kind = detect_rdm_kind(&template.sheet_names)?;

    let setting = repo::get_setting(&state.pool).await?;
    let all_items =
        repo::find_items_by_assignment(&state.pool, input.teaching_assignment_id).await?;
    let (selected, items_not_sent) =
        select_fill_items(kind, &setting, &all_items, input.item_ids.as_deref())?;

    let meta = resolve_assignment_meta(state, input.teaching_assignment_id).await?;
    let warning = build_class_subject_warning(
        template.e2.as_deref(),
        &meta.classroom_code,
        meta.classroom_name.as_deref(),
        &meta.subject_name,
    );
    let roster = load_active_roster(state, meta.classroom_id, meta.semester_id).await?;
    let match_res = match_students(&template.rows, &roster);
    let item_ids: Vec<Uuid> = selected.iter().map(|i| i.id).collect();
    let matched_enr_ids: Vec<Uuid> = match_res.matched.values().copied().collect();
    let score_map = repo::find_scores_for_items(&state.pool, &item_ids, &matched_enr_ids).await?;

    let (patches, sheets) = build_patches(kind, &selected, &match_res.matched, &score_map);
    let output_bytes = patch_rdm_template(&input.file_bytes, &patches, RDM_MAX_UNCOMPRESSED_BYTES)?;

    Ok(RdmFillResponseDto {
        file_name: build_filled_file_name(&input.original_file_name),
        file_base64: BASE64.encode(output_bytes),
        summary: RdmFillSummaryDto {
            kind,
            class_subject_warning: warning,
            sheets,
            unmatched_rows: match_res.unmatched_rows,
            ambiguous_rows: match_res.ambiguous_rows,
            missing_students: match_res.missing.into_iter().map(|s| s.name).collect(),
            items_not_sent,
        },
    })
}
