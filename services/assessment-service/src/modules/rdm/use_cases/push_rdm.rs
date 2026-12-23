use platform_core::error::AppError;
use uuid::Uuid;

use super::super::cipher::RdmCredentialCipher;
use super::super::dtos_push::{RdmPushResponseDto, RdmPushStatus, RdmPushStep};
use super::super::repo::push_repo::{self, RecordRdmPushInput};
use super::helpers::{assert_teaches_user_id, load_active_roster};
use super::push_rdm_compare::send_and_verify;
use super::push_rdm_helpers::{
    PushFailure, PushStop, RDM_RESEND_MESSAGE, find_rdm_class, sync_weights_if_needed,
};
use super::push_rdm_upload::{has_unsent_for_assignment, upload_templates};
use super::rdm_account::{login_teacher, require_cipher};
use crate::platform::academic_lookup::TeachingAssignmentDetail;
use crate::shared::grading_query::find_latest_submissions;
use crate::state::AssessmentState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActingAs {
    Teacher,
    Operator,
}

#[derive(Debug, Clone)]
pub struct PushRdmInput {
    pub user_id: Uuid,
    pub teaching_assignment_id: Uuid,
    pub confirm_resend: bool,
    pub acting_as: ActingAs,
    pub batch_id: Option<Uuid>,
}

async fn finish_push(
    state: &AssessmentState,
    input: &PushRdmInput,
    result: RdmPushResponseDto,
) -> Result<RdmPushResponseDto, AppError> {
    push_repo::record_push(
        &state.pool,
        &RecordRdmPushInput {
            teaching_assignment_id: input.teaching_assignment_id,
            pushed_by_id: input.user_id,
            batch_id: input.batch_id,
            status: result.status,
            step: result.step,
            message: result.message.clone(),
            written: i32::try_from(result.written).unwrap_or(i32::MAX),
        },
    )
    .await?;
    Ok(result)
}

async fn prepare_class_for_upload(
    session: &dyn super::super::gateway::RdmSession,
    rdm_class_id: &str,
    confirm_resend: bool,
    snapshot: &crate::shared::submission_rows::ScoreSubmissionRecord,
) -> Result<(), PushFailure> {
    let before = session.rows(rdm_class_id).await?;
    if before.sent && !confirm_resend {
        return Err(PushFailure::App(AppError::Conflict {
            code: Some("RDM_ALREADY_SENT".to_owned()),
            message: RDM_RESEND_MESSAGE.to_owned(),
        }));
    }
    sync_weights_if_needed(session, rdm_class_id, before.weights, snapshot).await?;
    if before.sent {
        session.cancel_send(rdm_class_id).await?;
    }
    Ok(())
}

async fn run_push_steps(
    state: &AssessmentState,
    input: &PushRdmInput,
    cipher: &RdmCredentialCipher,
    detail: &TeachingAssignmentDetail,
) -> Result<RdmPushResponseDto, PushFailure> {
    let snapshots = find_latest_submissions(&state.pool, &[detail.id]).await?;
    let Some(snapshot) = snapshots.get(&detail.id) else {
        return Err(PushStop {
            status: RdmPushStatus::Skipped,
            step: RdmPushStep::Snapshot,
            message: "Belum ada nilai yang dikirim ke wali kelas".to_owned(),
            differences: Vec::new(),
        }
        .into());
    };
    let session = login_teacher(state, detail, cipher).await?;
    let rdm_class_id = find_rdm_class(session.as_ref(), detail).await?;
    prepare_class_for_upload(
        session.as_ref(),
        &rdm_class_id,
        input.confirm_resend,
        snapshot,
    )
    .await?;
    let roster = load_active_roster(state, detail.classroom_id, detail.semester_id).await?;
    upload_templates(
        state,
        session.as_ref(),
        &rdm_class_id,
        snapshot,
        detail,
        &roster,
    )
    .await?;
    let after = session.rows(&rdm_class_id).await?;
    send_and_verify(
        session.as_ref(),
        &rdm_class_id,
        &after.rows,
        snapshot,
        detail,
        &roster,
    )
    .await?;
    let unsent_changes = has_unsent_for_assignment(state, snapshot, &roster, detail.id).await?;
    Ok(RdmPushResponseDto {
        status: RdmPushStatus::Success,
        step: None,
        message: "Nilai terkirim ke RDM".to_owned(),
        written: after.rows.len(),
        unsent_changes,
        differences: Vec::new(),
    })
}

pub async fn push_rdm_unlocked(
    state: &AssessmentState,
    input: PushRdmInput,
    cipher: &RdmCredentialCipher,
) -> Result<RdmPushResponseDto, AppError> {
    let details = state
        .academic
        .list_teaching_assignments(&[input.teaching_assignment_id])
        .await?;
    let detail = details
        .into_iter()
        .find(|d| d.id == input.teaching_assignment_id)
        .ok_or_else(|| AppError::not_found("Penugasan mengajar tidak ditemukan"))?;
    let outcome = match run_push_steps(state, &input, cipher, &detail).await {
        Ok(success) => success,
        Err(PushFailure::Stop(stop)) => RdmPushResponseDto {
            status: stop.status,
            step: Some(stop.step),
            message: stop.message,
            written: 0,
            unsent_changes: false,
            differences: stop.differences,
        },
        Err(PushFailure::Gateway(err)) => RdmPushResponseDto {
            status: RdmPushStatus::Failed,
            step: Some(err.step.into()),
            message: err.message,
            written: 0,
            unsent_changes: false,
            differences: Vec::new(),
        },
        Err(PushFailure::App(AppError::BadRequest { message, .. })) => RdmPushResponseDto {
            status: RdmPushStatus::Failed,
            step: Some(RdmPushStep::Template),
            message,
            written: 0,
            unsent_changes: false,
            differences: Vec::new(),
        },
        Err(PushFailure::App(other)) => return Err(other),
    };
    finish_push(state, &input, outcome).await
}

pub async fn push_rdm(
    state: &AssessmentState,
    input: PushRdmInput,
) -> Result<RdmPushResponseDto, AppError> {
    let cipher = require_cipher(&state.rdm_config)?;
    if input.acting_as == ActingAs::Teacher {
        assert_teaches_user_id(state, input.user_id, input.teaching_assignment_id).await?;
    }
    let _guard = state.rdm_push_lock.try_acquire()?;
    push_rdm_unlocked(state, input, &cipher).await
}
