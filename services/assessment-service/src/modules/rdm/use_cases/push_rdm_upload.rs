use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{RDM_MAX_UNCOMPRESSED_BYTES, RdmKind, RosterStudent, match_students};
use super::super::dtos_push::{RdmPushStatus, RdmPushStep};
use super::super::gateway::{RdmSession, RdmTemplateKind};
use super::super::plan_sheets::{
    PlanRdmSheetsInput, PlannedRdmSheet, plan_rdm_sheets, snapshot_to_rdm_input,
};
use super::super::repo;
use super::super::zip_patcher::{
    RdmTemplateReadResult, patch_rdm_template, read_rdm_template_rows,
};
use super::push_rdm_helpers::{PushFailure, PushStop, assert_all_matched};
use crate::platform::academic_lookup::TeachingAssignmentDetail;
use crate::shared::grading::is_type_weighted;
use crate::shared::grading_query::find_live_scores_for_report_card;
use crate::shared::signers::resolve_default_passing_score;
use crate::shared::submission_rows::ScoreSubmissionRecord;
use crate::shared::unsent_scores::has_unsent_scores;
use crate::state::AssessmentState;

const KINDS: [RdmTemplateKind; 2] = [RdmTemplateKind::Sumatif, RdmTemplateKind::Sas];

fn kind_to_domain(kind: RdmTemplateKind) -> RdmKind {
    match kind {
        RdmTemplateKind::Sumatif => RdmKind::Sumatif,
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
        return Err(PushStop {
            status: RdmPushStatus::Failed,
            step: RdmPushStep::Import,
            message: format!(
                "RDM hanya menyimpan {} dari {sheet_count} sheet nilai {}",
                res.imported + res.duplicates,
                kind.label()
            ),
            differences: Vec::new(),
        }
        .into());
    }
    if res.rejected > 0 {
        return Err(PushStop {
            status: RdmPushStatus::Failed,
            step: RdmPushStep::Import,
            message: format!("RDM menolak {} baris nilai {}", res.rejected, kind.label()),
            differences: Vec::new(),
        }
        .into());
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
        let tw = (kind == RdmTemplateKind::Sumatif && is_type_weighted(&plan.type_weights))
            .then_some(&plan.type_weights);
        let sheets = plan_rdm_sheets(&PlanRdmSheetsInput {
            kind: kind_to_domain(kind),
            items: &plan.items,
            sumatif_types: &setting.sumatif_types,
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
    let mut live = Vec::new();
    for student in roster {
        let rows = find_live_scores_for_report_card(
            &state.pool,
            state.academic.as_ref(),
            student.enrollment_id,
        )
        .await?;
        live.extend(
            rows.into_iter()
                .filter(|row| row.assessment_item.teaching_assignment.id == ta_id),
        );
    }
    let listed: HashSet<Uuid> = roster.iter().map(|s| s.enrollment_id).collect();
    Ok(has_unsent_scores(&live, Some(snapshot), &listed))
}
