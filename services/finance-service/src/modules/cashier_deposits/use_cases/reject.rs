use jiff::Timestamp;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::{enrich_cashier_deposit, write_deposit_audit};
use crate::modules::cashier_deposits::domain::{
    assert_rejectable_status, validate_rejection_reason,
};
use crate::modules::cashier_deposits::dto::{CashierDepositDto, RejectCashierDepositRequest};
use crate::modules::cashier_deposits::repo::{reader, writer};
use crate::state::FinanceState;

pub(in crate::modules::cashier_deposits) async fn execute(
    state: &FinanceState,
    id: Uuid,
    req: RejectCashierDepositRequest,
    actor_id: Uuid,
) -> Result<CashierDepositDto, AppError> {
    let reason = validate_rejection_reason(&req.rejection_reason)?;

    let mut tx = state.pool.begin().await?;
    let locked = reader::find_by_id_for_update_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Setoran kasir tidak ditemukan"))?;
    assert_rejectable_status(locked.status)?;

    let rejected =
        writer::mark_rejected_tx(&mut tx, locked.id, actor_id, Timestamp::now(), &reason).await?;
    tx.commit().await?;

    write_deposit_audit(
        state,
        actor_id,
        "finance-deposits.reject",
        rejected.id,
        json!({
            "depositNumber": rejected.deposit_number,
            "rejectionReason": reason,
        }),
    )
    .await;

    let enriched = enrich_cashier_deposit(state, rejected).await?;
    Ok(CashierDepositDto::from(enriched))
}
