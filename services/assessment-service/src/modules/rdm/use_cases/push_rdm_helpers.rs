use service_kit::error::{AppError, Refusal};
use uuid::Uuid;

use super::super::domain::{RosterStudent, match_students};
use super::super::dtos_push::{RdmPushDifferenceDto, RdmPushStatus, RdmPushStep};
use super::super::gateway::{RdmClassWeights, RdmGatewayError, RdmSession, RdmTemplateKind};
use super::super::match_class::{RdmClassMatch, match_rdm_class};
use super::super::plan_sheets::snapshot_to_rdm_input;
use super::super::repo::push_repo;
use super::super::zip_patcher::RdmTemplateReadResult;
use crate::clients::academic_lookup::TeachingAssignmentDetail;
use crate::shared::grading::{final_weights_of, round_half_up};
use crate::shared::submission_rows::ScoreSubmissionRecord;
use crate::state::AssessmentState;

pub(super) struct PushStop {
    pub status: RdmPushStatus,
    pub step: RdmPushStep,
    pub refusal: Refusal,
    pub differences: Vec<RdmPushDifferenceDto>,
}

impl PushStop {
    pub(super) fn failed(step: RdmPushStep, refusal: Refusal) -> Self {
        Self {
            status: RdmPushStatus::Failed,
            step,
            refusal,
            differences: Vec::new(),
        }
    }

    pub(super) fn skipped(step: RdmPushStep, code: &str) -> Self {
        Self {
            status: RdmPushStatus::Skipped,
            ..Self::failed(step, Refusal::new(code))
        }
    }
}

pub(super) enum PushFailure {
    Stop(PushStop),
    Gateway(RdmGatewayError),
    App(AppError),
}

impl From<PushStop> for PushFailure {
    fn from(value: PushStop) -> Self {
        Self::Stop(value)
    }
}

impl From<RdmGatewayError> for PushFailure {
    fn from(value: RdmGatewayError) -> Self {
        Self::Gateway(value)
    }
}

impl From<AppError> for PushFailure {
    fn from(value: AppError) -> Self {
        Self::App(value)
    }
}

pub(super) struct ManualOverride {
    pub score: i32,
    pub name: String,
}

pub(super) async fn list_rdm_targets(
    state: &AssessmentState,
    semester_id: Uuid,
) -> Result<Vec<TeachingAssignmentDetail>, AppError> {
    let ids = push_repo::candidate_teaching_assignment_ids(&state.pool).await?;
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut details: Vec<TeachingAssignmentDetail> = state
        .academic
        .list_teaching_assignments(&ids)
        .await?
        .into_iter()
        .filter(|detail| detail.semester_id == semester_id)
        .collect();
    details.sort_by_key(|detail| {
        let cls = detail
            .classroom_name
            .as_deref()
            .unwrap_or(&detail.classroom_code);
        format!("{cls} {}", detail.subject_name).to_lowercase()
    });
    Ok(details)
}

pub(super) async fn find_rdm_class(
    session: &dyn RdmSession,
    detail: &TeachingAssignmentDetail,
) -> Result<String, PushFailure> {
    let entries = session.classes().await?;
    let mut names = Vec::new();
    if let Some(name) = detail.classroom_name.as_deref().filter(|s| !s.is_empty()) {
        names.push(name);
    }
    if !detail.classroom_code.is_empty() {
        names.push(detail.classroom_code.as_str());
    }
    let mut ambiguous = false;
    for name in &names {
        match match_rdm_class(&entries, name, &detail.subject_name) {
            RdmClassMatch::Matched(found) => return Ok(found.rdm_class_id),
            RdmClassMatch::Ambiguous { .. } => ambiguous = true,
            RdmClassMatch::None { .. } => {}
        }
    }
    let offered: Vec<String> = entries
        .iter()
        .map(|entry| format!("{} {}", entry.class_name, entry.subject_name))
        .collect();
    let code = if ambiguous {
        "RDM_CLASS_AMBIGUOUS"
    } else {
        "RDM_CLASS_NOT_FOUND"
    };
    let refusal = Refusal::new(code)
        .with("classroom", names.first().copied().unwrap_or(""))
        .with("subject", &detail.subject_name)
        .with("offered", offered);
    Err(PushStop::failed(RdmPushStep::Classes, refusal).into())
}

pub(super) async fn sync_weights_if_needed(
    session: &dyn RdmSession,
    rdm_class_id: &str,
    before_weights: RdmClassWeights,
    snapshot: &ScoreSubmissionRecord,
) -> Result<(), PushFailure> {
    let app = final_weights_of(&snapshot_to_rdm_input(snapshot, &[]).type_weights);
    let lhs = before_weights.summative * app.sas;
    let rhs = before_weights.final_weight * app.summative;
    let before_zero = before_weights.summative + before_weights.final_weight <= 0.0;
    if ((lhs - rhs).abs() > 1e-9 || before_zero) && (app.summative + app.sas) > 0.0 {
        let summative = round_half_up((100.0 * app.summative) / (app.summative + app.sas));
        let final_weight = 100 - summative;
        session
            .save_weights(
                rdm_class_id,
                RdmClassWeights {
                    summative: f64::from(summative),
                    final_weight: f64::from(final_weight),
                },
            )
            .await?;
    }
    Ok(())
}

pub(super) fn assert_all_matched(
    kind: RdmTemplateKind,
    template: &RdmTemplateReadResult,
    roster: &[RosterStudent],
) -> Result<(), PushStop> {
    let result = match_students(&template.rows, roster);
    let mut mismatches: Vec<Refusal> = result
        .missing
        .into_iter()
        .map(|student| Refusal::new("RDM_STUDENT_MISSING").with("student", student.name))
        .collect();
    for row in result
        .unmatched_rows
        .into_iter()
        .chain(result.ambiguous_rows)
    {
        let nis = template
            .rows
            .iter()
            .find(|entry| entry.row == row)
            .map(|entry| entry.nis.as_str())
            .filter(|nis| !nis.is_empty())
            .unwrap_or("-");
        mismatches.push(
            Refusal::new("RDM_ROW_UNMATCHED")
                .with("row", row)
                .with("nis", nis),
        );
    }
    if !mismatches.is_empty() {
        let refusal = Refusal::new("RDM_STUDENTS_MISMATCH")
            .with("kind", kind.as_str())
            .with("mismatches", mismatches);
        return Err(PushStop::failed(RdmPushStep::Match, refusal));
    }
    Ok(())
}
