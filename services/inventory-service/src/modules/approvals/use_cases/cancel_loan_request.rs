use service_kit::error::AppError;
use sqlx::PgConnection;
use uuid::Uuid;

use super::process_approval::lock_and_verify_pending;
use crate::modules::approvals::repo;
use crate::modules::approvals::repo::loan_consequence_repo::LoanConsequenceParams;
use crate::modules::reference_data::domain::InventoryStatusKey;

pub(crate) async fn execute(
    tx: &mut PgConnection,
    loan_id: Uuid,
    caller_id: Uuid,
) -> Result<(), AppError> {
    let request = repo::loan_consequence_repo::find_loan_request(tx, loan_id)
        .await?
        .ok_or_else(|| AppError::not_found("ASSET_LOAN_NOT_FOUND"))?;
    if request.requester_id != caller_id {
        return Err(AppError::forbidden("LOAN_REQUESTER_ONLY"));
    }
    let instance_id = request
        .workflow_instance_id
        .ok_or_else(|| AppError::conflict("APPROVAL_NOT_PENDING"))?;
    lock_and_verify_pending(tx, instance_id).await?;

    let loan_status_id =
        repo::fetch_system_status_id(tx, InventoryStatusKey::LoanCancelled).await?;
    let unit_status_id = repo::fetch_system_status_id(tx, InventoryStatusKey::Available).await?;
    let tx_type_id = repo::fetch_transaction_type_id(tx, "TX-LOAN-CANCEL").await?;
    repo::approval_commands::update_instance_status(tx, instance_id, loan_status_id).await?;
    repo::loan_consequence_repo::apply_loan_consequence(
        tx,
        &LoanConsequenceParams {
            loan_id,
            loan_status_id,
            unit_status_id,
            tx_type_id,
            operation_id: loan_id,
            caller_id,
            note: "Peminjaman dibatalkan oleh peminjam",
        },
    )
    .await
}
