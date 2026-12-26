use std::collections::{HashMap, HashSet};

use service_kit::error::{AppError, Refusal};
use uuid::Uuid;

use super::super::domain::{RDM_MAX_UNCOMPRESSED_BYTES, RdmKind, RosterStudent, match_students};
use super::super::dtos_push::RdmPushStep;
use super::super::gateway::{RdmSession, RdmTemplateKind};
use super::super::plan_sheets::{
    PlanRdmSheetsInput, PlannedRdmSheet, plan_rdm_sheets, snapshot_to_rdm_input,
};
use super::super::repo;
use super::super::zip_patcher::{
    RdmTemplateReadResult, patch_rdm_template, read_rdm_template_rows,
};
use super::push_rdm_helpers::{PushFailure, PushStop, assert_all_matched};
use crate::clients::academic_lookup::TeachingAssignmentDetail;
use crate::modules::homeroom::repo::find_live_scores_batch;
use crate::shared::grading::is_type_weighted;
use crate::shared::signers::resolve_default_passing_score;
use crate::shared::submission_rows::ScoreSubmissionRecord;
use crate::shared::unsent_scores::has_unsent_scores;
use crate::state::AssessmentState;

const KINDS: [RdmTemplateKind; 2] = [RdmTemplateKind::Summative, RdmTemplateKind::Sas];

fn kind_to_domain(kind: RdmTemplateKind) -> RdmKind {
    match kind {
        RdmTemplateKind::Summative => RdmKind::Summative,
        RdmTemplateKind::Sas => RdmKind::Sas,
    }
}

async fn download_and_match_templates(
    session: &dyn RdmSession,
    rdm_class_id: &str,
    roster: &[RosterStudent],
) -> Result<
    (
        HashMap<RdmTemplateKind, Vec<u8>>,
        HashMap<RdmTemplateKind, RdmTemplateReadResult>,
    ),
    PushFailure,
> {
    let mut templates = HashMap::new();
    let mut read = HashMap::new();
    for kind in KINDS {
        let bytes = session.template(kind, rdm_class_id).await?;
        let parsed = read_rdm_template_rows(&bytes, RDM_MAX_UNCOMPRESSED_BYTES)?;
        assert_all_matched(kind, &parsed, roster)?;
        templates.insert(kind, bytes);
        read.insert(kind, parsed);
    }
    Ok((templates, read))
}

async fn import_one_kind(
    session: &dyn RdmSession,
    rdm_class_id: &str,
    kind: RdmTemplateKind,
    template_bytes: &[u8],
    sheets: Vec<PlannedRdmSheet>,
) -> Result<(), PushFailure> {
    if sheets.is_empty() {
        return Ok(());
    }
    let sheet_count = sheets.len();
    let patches: Vec<_> = sheets
        .into_iter()
        .map(PlannedRdmSheet::into_sheet_patch)
        .collect();
    let output_bytes = patch_rdm_template(template_bytes, &patches, RDM_MAX_UNCOMPRESSED_BYTES)?;
    let res = session
        .import_workbook(
            kind,
            rdm_class_id,
            &output_bytes,
            &format!("RDM-{}.xlsx", kind.label()),
        )
        .await?;
    if res.imported + res.duplicates < sheet_count {
        let refusal = Refusal::new("RDM_SHEETS_NOT_SAVED")
            .with("saved", res.imported + res.duplicates)
            .with("total", sheet_count)
            .with("kind", kind.as_str());
        return Err(PushStop::failed(RdmPushStep::Import, refusal).into());
    }
    if res.rejected > 0 {
        let refusal = Refusal::new("RDM_ROWS_REJECTED")
            .with("count", res.rejected)
            .with("kind", kind.as_str());
        return Err(PushStop::failed(RdmPushStep::Import, refusal).into());
    }
    Ok(())
}

pub(super) async fn upload_templates(
    state: &AssessmentState,
    session: &dyn RdmSession,
    rdm_class_id: &str,
    snapshot: &ScoreSubmissionRecord,
    detail: &TeachingAssignmentDetail,
    roster: &[RosterStudent],
) -> Result<(), PushFailure> {
    let (templates, read) = download_and_match_templates(session, rdm_class_id, roster).await?;
    let (setting, live_items) = tokio::try_join!(
        repo::get_setting(&state.pool),
        repo::find_items_by_assignment(&state.pool, detail.id),
    )?;
    let kktp_pairs: Vec<(Uuid, Option<i32>)> =
        live_items.into_iter().map(|i| (i.id, i.kktp)).collect();
    let plan = snapshot_to_rdm_input(snapshot, &kktp_pairs);
    let fallback_kktp = match detail.passing_score {
        Some(score) => Some(score),
        None => Some(resolve_default_passing_score(state.academic.as_ref()).await?),
    };
    for kind in KINDS {
        let parsed = &read[&kind];
        let students: Vec<(u32, Uuid)> = match_students(&parsed.rows, roster)
            .matched
            .into_iter()
            .collect();
        let tw = (kind == RdmTemplateKind::Summative && is_type_weighted(&plan.type_weights))
            .then_some(&plan.type_weights);
        let sheets = plan_rdm_sheets(&PlanRdmSheetsInput {
            kind: kind_to_domain(kind),
            items: &plan.items,
            summative_types: &setting.summative_types,
            sas_type: setting.sas_type,
            score_map: &plan.score_map,
            students: &students,
            type_weights: tw,
            template_sheet_count: parsed.sheet_names.len(),
            item_ids: None,
            fallback_kktp,
        })?;
        import_one_kind(session, rdm_class_id, kind, &templates[&kind], sheets).await?;
    }
    Ok(())
}

pub(super) async fn has_unsent_for_assignment(
    state: &AssessmentState,
    snapshot: &ScoreSubmissionRecord,
    roster: &[RosterStudent],
    ta_id: Uuid,
) -> Result<bool, AppError> {
    let enrollment_ids: Vec<Uuid> = roster.iter().map(|s| s.enrollment_id).collect();
    let live: Vec<_> =
        find_live_scores_batch(&state.pool, state.academic.as_ref(), &enrollment_ids)
            .await?
            .into_iter()
            .filter(|row| row.assessment_item.teaching_assignment.id == ta_id)
            .collect();
    let listed: HashSet<Uuid> = enrollment_ids.into_iter().collect();
    Ok(has_unsent_scores(&live, Some(snapshot), &listed))
}
