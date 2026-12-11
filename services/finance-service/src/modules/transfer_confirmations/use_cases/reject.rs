use jiff::Timestamp;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::write_confirmation_audit;
use crate::modules::transfer_confirmations::domain::{
    assert_pending_status, validate_rejection_reason,
};
use crate::modules::transfer_confirmations::dto::{
    RejectTransferConfirmationRequest, TransferConfirmationDto,
};
use crate::modules::transfer_confirmations::repo::{reader, writer};
use crate::state::FinanceState;

pub(in crate::modules::transfer_confirmations) async fn execute(
    state: &FinanceState,
    id: Uuid,
    req: RejectTransferConfirmationRequest,
    actor_id: Uuid,
) -> Result<TransferConfirmationDto, AppError> {
    let reason = validate_rejection_reason(&req.rejection_reason)?;

    let mut tx = state.pool.begin().await?;
    let locked = reader::find_by_id_for_update_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Konfirmasi transfer tidak ditemukan"))?;
    assert_pending_status(locked.status)?;
    let rejected =
        writer::mark_rejected_tx(&mut tx, locked.id, &reason, actor_id, Timestamp::now()).await?;
    tx.commit().await?;

    write_confirmation_audit(
        state,
        actor_id,
        "finance-transfer-confirmations.reject",
        rejected.id,
        json!({
            "confirmationNumber": rejected.confirmation_number,
            "rejectionReason": reason,
        }),
    )
    .await;

    Ok(TransferConfirmationDto::from(rejected))
}
