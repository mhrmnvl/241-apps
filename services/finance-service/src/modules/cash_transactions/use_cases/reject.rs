use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::write_tx_audit;
use crate::modules::cash_transactions::domain::{assert_rejectable_status, normalize_reason};
use crate::modules::cash_transactions::dto::{CashTransactionDto, RejectCashTransactionRequest};
use crate::modules::cash_transactions::repo::reader::find_by_id_for_update_tx;
use crate::modules::cash_transactions::repo::writer::reject_tx;
use crate::state::FinanceState;

pub(in crate::modules::cash_transactions) async fn execute(
    state: &FinanceState,
    id: Uuid,
    req: RejectCashTransactionRequest,
    actor_id: Uuid,
) -> Result<CashTransactionDto, AppError> {
    let reason = normalize_reason(&req.rejection_reason, "Alasan penolakan")?;

    let mut tx = state.pool.begin().await?;
    let existing = find_by_id_for_update_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Transaksi kas tidak ditemukan"))?;
    assert_rejectable_status(existing.status)?;

    let rejected = reject_tx(&mut tx, existing.id, &reason).await?;
    tx.commit().await?;

    write_tx_audit(
        state,
        actor_id,
        "finance-transactions.reject",
        rejected.id,
        json!({
            "documentNumber": rejected.document_number,
            "rejectionReason": reason,
        }),
    )
    .await;

    Ok(CashTransactionDto::from(rejected))
}
