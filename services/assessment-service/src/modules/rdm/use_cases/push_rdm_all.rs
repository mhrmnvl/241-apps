use platform_core::error::AppError;
use uuid::Uuid;

use super::super::cipher::RdmCredentialCipher;
use super::super::dtos_push::RdmPushStatus;
use super::super::repo::push_repo::{self, RecordRdmPushInput};
use super::push_rdm::{ActingAs, PushRdmInput, push_rdm_unlocked};
use super::push_rdm_helpers::list_rdm_targets;
use super::rdm_account::require_cipher;
use crate::state::AssessmentState;

fn error_message_for_record(err: &AppError) -> String {
    match err {
        AppError::Internal { .. } => "Pengiriman ke RDM gagal".to_owned(),
        other => other.to_string(),
    }
}

pub async fn run_push_all(
    state: &AssessmentState,
    batch_id: Uuid,
    user_id: Uuid,
    semester_id: Uuid,
    confirm_resend: bool,
    cipher: &RdmCredentialCipher,
) -> Result<(), AppError> {
    let targets = list_rdm_targets(state, semester_id).await?;
    for target in targets {
        let res = push_rdm_unlocked(
            state,
            PushRdmInput {
                user_id,
                teaching_assignment_id: target.id,
                confirm_resend,
                acting_as: ActingAs::Operator,
                batch_id: Some(batch_id),
            },
            cipher,
        )
        .await;
        if let Err(err) = res {
            let status = if matches!(err, AppError::Conflict { .. }) {
                RdmPushStatus::Skipped
            } else {
                RdmPushStatus::Failed
            };
            push_repo::record_push(
                &state.pool,
                &RecordRdmPushInput {
                    teaching_assignment_id: target.id,
                    pushed_by_id: user_id,
                    batch_id: Some(batch_id),
                    status,
                    step: None,
                    message: error_message_for_record(&err),
                    written: 0,
                },
            )
            .await?;
        }
    }
    Ok(())
}

pub fn start_push_all(
    state: &AssessmentState,
    user_id: Uuid,
    semester_id: Uuid,
    confirm_resend: bool,
) -> Result<Uuid, AppError> {
    let cipher = require_cipher(&state.rdm_config)?;
    let guard = state.rdm_push_lock.try_acquire()?;
    let batch_id = Uuid::new_v4();
    let owned_state = state.clone();
    tokio::spawn(async move {
        let _guard = guard;
        if let Err(err) = run_push_all(
            &owned_state,
            batch_id,
            user_id,
            semester_id,
            confirm_resend,
            &cipher,
        )
        .await
        {
            tracing::error!(%batch_id, error = %err, "RDM batch stopped");
        }
    });
    Ok(batch_id)
}
