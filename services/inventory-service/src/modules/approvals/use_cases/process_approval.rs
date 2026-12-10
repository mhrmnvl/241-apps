use platform_core::error::AppError;
use serde::Deserialize;
use sqlx::{PgConnection, PgPool};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::approvals::domain::{
    ApprovalConsequenceDto, ApprovalDecision, ApprovalProcessResultDto, PlannedOutcome,
    check_separation_of_duties, plan_approval_outcome,
};
use crate::modules::approvals::repo;
use crate::modules::approvals::repo::approval_commands::{InsertLogParams, LockedInstance};
use crate::modules::approvals::repo::loan_consequence_repo::{LoanConsequenceParams, LockedLoan};
use crate::modules::reference_data::domain::{InventoryStatusKey, optional_trimmed_len};

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApproveActionInput {
    pub action: ApprovalDecision,
    pub note: Option<String>,
    pub forward_to_next_approver: Option<bool>,
}

async fn lock_and_verify_pending(
    tx: &mut PgConnection,
    instance_id: Uuid,
) -> Result<LockedInstance, AppError> {
    let instance = repo::approval_commands::lock_instance(tx, instance_id)
        .await?
        .ok_or_else(|| AppError::not_found("Permintaan persetujuan tidak ditemukan"))?;
    let loan_pending_id = repo::fetch_system_status_id(tx, InventoryStatusKey::LoanPending).await?;
    let logged =
        repo::approval_commands::step_log_exists(tx, instance.id, instance.current_step_sequence)
            .await?;
    if instance.status_id != loan_pending_id || logged {
        return Err(AppError::bad_request_code(
            "APPROVAL_NOT_PENDING",
            "Permintaan persetujuan sudah tidak dalam status menunggu",
        ));
    }
    Ok(instance)
}

async fn apply_terminal_consequence(
    tx: &mut PgConnection,
    outcome: PlannedOutcome,
    instance_id: Uuid,
    loan: Option<&LockedLoan>,
    log_id: Uuid,
    caller_id: Uuid,
    note: Option<&str>,
) -> Result<(), AppError> {
    let (loan_key, unit_key, tx_code) = match outcome {
        PlannedOutcome::Reject => (
            InventoryStatusKey::LoanRejected,
            InventoryStatusKey::Available,
            "TX-LOAN-CANCEL",
        ),
        PlannedOutcome::ApproveFinal => (
            InventoryStatusKey::LoanApproved,
            InventoryStatusKey::Loaned,
            "TX-LOAN-OUT",
        ),
        PlannedOutcome::ApproveStep => return Ok(()),
    };
    let loan_status_id = repo::fetch_system_status_id(tx, loan_key).await?;
    let unit_status_id = repo::fetch_system_status_id(tx, unit_key).await?;
    let tx_type_id = repo::fetch_transaction_type_id(tx, tx_code).await?;
    repo::approval_commands::update_instance_status(tx, instance_id, loan_status_id).await?;

    let Some(locked_loan) = loan else {
        return Ok(());
    };
    let hist_note = if outcome == PlannedOutcome::Reject {
        format!("Peminjaman ditolak ({})", note.unwrap_or("Tanpa catatan"))
    } else {
        format!(
            "Peminjaman disetujui penuh (No. Peminjaman: {})",
            locked_loan.loan_number
        )
    };
    repo::loan_consequence_repo::apply_loan_consequence(
        tx,
        &LoanConsequenceParams {
            loan_id: locked_loan.id,
            loan_status_id,
            unit_status_id,
            tx_type_id,
            log_id,
            caller_id,
            note: &hist_note,
        },
    )
    .await
}

async fn execute_outcome(
    tx: &mut PgConnection,
    instance: &LockedInstance,
    loan: Option<&LockedLoan>,
    outcome: PlannedOutcome,
    next_step_seq: Option<i32>,
    caller_id: Uuid,
    note: Option<&str>,
) -> Result<ApprovalProcessResultDto, AppError> {
    let log = repo::approval_commands::insert_log(
        tx,
        &InsertLogParams {
            instance_id: instance.id,
            step_sequence: instance.current_step_sequence,
            approver_id: caller_id,
            action_id: outcome.action_id(),
            note,
            consequence_type: outcome.consequence_type(),
            consequence_status: outcome.consequence_status(),
        },
    )
    .await?;

    let reported_next = if outcome == PlannedOutcome::ApproveStep {
        let seq = next_step_seq
            .ok_or_else(|| AppError::internal("missing next step sequence on forward"))?;
        repo::approval_commands::advance_instance_step(tx, instance.id, seq).await?;
        Some(seq)
    } else {
        apply_terminal_consequence(tx, outcome, instance.id, loan, log.id, caller_id, note).await?;
        None
    };

    Ok(ApprovalProcessResultDto {
        success: true,
        action: outcome.process_action(),
        next_step_sequence: reported_next,
        consequence: ApprovalConsequenceDto {
            consequence_type: outcome.consequence_type(),
            status: outcome.consequence_status(),
            error: None,
        },
        log,
        retryable: false,
    })
}

async fn process_in_tx(
    tx: &mut PgConnection,
    instance_id: Uuid,
    caller_id: Uuid,
    input: &ApproveActionInput,
    note: Option<&str>,
) -> Result<ApprovalProcessResultDto, AppError> {
    let instance = lock_and_verify_pending(tx, instance_id).await?;
    let workflow = repo::workflow_repo::get_workflow(tx, instance.workflow_id)
        .await?
        .ok_or_else(|| AppError::internal("approval workflow missing for instance"))?;
    if !workflow
        .steps
        .iter()
        .any(|s| s.step_sequence == instance.current_step_sequence)
    {
        return Err(AppError::bad_request("Tahap persetujuan aktif tidak valid"));
    }
    let next_step = workflow
        .steps
        .iter()
        .find(|s| s.step_sequence == instance.current_step_sequence + 1);
    let loan = if workflow.target_entity == "InventoryLoan" {
        Some(
            repo::loan_consequence_repo::lock_loan(tx, instance.reference_id)
                .await?
                .ok_or_else(|| AppError::not_found("Data peminjaman tidak ditemukan"))?,
        )
    } else {
        None
    };
    let prior = repo::approval_commands::fetch_prior_approvers(tx, instance.id).await?;
    check_separation_of_duties(loan.as_ref().map(|l| l.requester_id), &prior, caller_id)?;
    let outcome = plan_approval_outcome(
        input.action,
        input.forward_to_next_approver,
        next_step.map(|s| s.is_mandatory),
    )?;
    execute_outcome(
        tx,
        &instance,
        loan.as_ref(),
        outcome,
        next_step.map(|s| s.step_sequence),
        caller_id,
        note,
    )
    .await
}

pub(in crate::modules::approvals) async fn execute(
    pool: &PgPool,
    instance_id: Uuid,
    caller_id: Uuid,
    mut input: ApproveActionInput,
) -> Result<ApprovalProcessResultDto, AppError> {
    let note = optional_trimmed_len("Catatan persetujuan", input.note.take(), None)?;
    let mut tx = pool.begin().await?;
    let result = process_in_tx(&mut tx, instance_id, caller_id, &input, note.as_deref()).await?;
    tx.commit().await?;
    Ok(result)
}
