use std::collections::HashSet;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::{AppError, Refusal};
use uuid::Uuid;

use super::super::domain::{RDM_MAX_UNCOMPRESSED_BYTES, RdmKind, detect_rdm_kind, match_students};
use super::super::domain_naming::{build_class_subject_warning, build_filled_file_name};
use super::super::dto::{
    RdmFillResponseDto, RdmFillSheetSummaryDto, RdmFillSummaryDto, RdmItemRefDto,
};
use super::super::plan_sheets::{
    PlanRdmSheetsInput, PlannedRdmSheet, RdmPlanItem, eligible_rdm_items, plan_rdm_sheets,
};
use super::super::repo;
use super::super::zip_patcher::{patch_rdm_template, read_rdm_template_rows};
use super::helpers::{assert_teaches, load_active_roster, resolve_assignment_meta};
use crate::state::AssessmentState;

pub(crate) struct FillRdmTemplateInput {
    pub teaching_assignment_id: Uuid,
    pub file_bytes: Vec<u8>,
    pub original_file_name: String,
    pub item_ids: Option<Vec<Uuid>>,
}

fn build_unsent_refs(eligible: &[&RdmPlanItem], planned: &[PlannedRdmSheet]) -> Vec<RdmItemRefDto> {
    let sent_ids: HashSet<Uuid> = planned
        .iter()
        .flat_map(|s| s.item_ids.iter().copied())
        .collect();
    let mut unsent: Vec<RdmItemRefDto> = eligible
        .iter()
        .filter(|i| !sent_ids.contains(&i.id))
        .map(|i| RdmItemRefDto {
            id: i.id,
            name: i.name.clone(),
        })
        .collect();
    unsent.sort_by(|a, b| a.name.cmp(&b.name));
    unsent
}

fn summarize_sheets(planned: &[PlannedRdmSheet]) -> Vec<RdmFillSheetSummaryDto> {
    planned
        .iter()
        .map(|sheet| RdmFillSheetSummaryDto {
            sheet_name: sheet.sheet_name.clone(),
            item_id: sheet.item_id.clone(),
            item_name: sheet.name.clone(),
            written: sheet.scores.len(),
        })
        .collect()
}

async fn load_plan_context(
    state: &AssessmentState,
    teaching_assignment_id: Uuid,
    kind: RdmKind,
) -> Result<
    (
        super::super::domain::RdmSetting,
        Vec<RdmPlanItem>,
        Option<std::collections::HashMap<crate::shared::types::AssessmentType, f64>>,
    ),
    AppError,
> {
    let (setting, raw_items) = tokio::try_join!(
        repo::get_setting(&state.pool),
        repo::find_items_by_assignment(&state.pool, teaching_assignment_id),
    )?;
    let all_items: Vec<RdmPlanItem> = raw_items
        .into_iter()
        .map(repo::RdmItemRow::into_plan_item)
        .collect::<Result<Vec<_>, _>>()?;
    let type_weights = if kind == RdmKind::Summative {
        repo::type_weighted_summative(&state.pool, teaching_assignment_id).await?
    } else {
        None
    };
    Ok((setting, all_items, type_weights))
}

fn build_fill_response(
    original_file_name: &str,
    file_bytes: &[u8],
    kind: RdmKind,
    warning: Option<Refusal>,
    match_res: super::super::domain::StudentMatchResult,
    eligible: &[&RdmPlanItem],
    planned: Vec<PlannedRdmSheet>,
) -> Result<RdmFillResponseDto, AppError> {
    let items_not_sent = build_unsent_refs(eligible, &planned);
    let sheets = summarize_sheets(&planned);
    let patches: Vec<_> = planned
        .into_iter()
        .map(PlannedRdmSheet::into_sheet_patch)
        .collect();
    let output_bytes = patch_rdm_template(file_bytes, &patches, RDM_MAX_UNCOMPRESSED_BYTES)?;
    Ok(RdmFillResponseDto {
        file_name: build_filled_file_name(original_file_name),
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

pub(crate) async fn execute(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    input: FillRdmTemplateInput,
) -> Result<RdmFillResponseDto, AppError> {
    assert_teaches(state, user, input.teaching_assignment_id).await?;
    let template = read_rdm_template_rows(&input.file_bytes, RDM_MAX_UNCOMPRESSED_BYTES)?;
    let kind = detect_rdm_kind(&template.sheet_names)?;
    let (setting, all_items, type_weights) =
        load_plan_context(state, input.teaching_assignment_id, kind).await?;
    let meta = resolve_assignment_meta(state, input.teaching_assignment_id).await?;
    let warning = build_class_subject_warning(
        template.e2.as_deref(),
        &meta.classroom_code,
        meta.classroom_name.as_deref(),
        &meta.subject_name,
    );
    let roster = load_active_roster(state, meta.classroom_id, meta.semester_id).await?;
    let match_res = match_students(&template.rows, &roster);
    let eligible = eligible_rdm_items(kind, &all_items, &setting.summative_types, setting.sas_type);
    let eligible_ids: Vec<Uuid> = eligible.iter().map(|i| i.id).collect();
    let matched_enr_ids: Vec<Uuid> = match_res.matched.values().copied().collect();
    let score_map =
        repo::find_scores_for_items(&state.pool, &eligible_ids, &matched_enr_ids).await?;
    let students: Vec<(u32, Uuid)> = match_res.matched.iter().map(|(&r, &e)| (r, e)).collect();
    let planned = plan_rdm_sheets(&PlanRdmSheetsInput {
        kind,
        items: &all_items,
        summative_types: &setting.summative_types,
        sas_type: setting.sas_type,
        score_map: &score_map,
        students: &students,
        type_weights: type_weights.as_ref(),
        template_sheet_count: template.sheet_names.len(),
        item_ids: type_weights
            .is_none()
            .then_some(input.item_ids.as_deref())
            .flatten(),
        fallback_kktp: None,
    })?;
    build_fill_response(
        &input.original_file_name,
        &input.file_bytes,
        kind,
        warning,
        match_res,
        &eligible,
        planned,
    )
}
