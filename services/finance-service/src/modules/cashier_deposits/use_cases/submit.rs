use jiff::Timestamp;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::{enrich_cashier_deposit, write_deposit_audit};
use crate::modules::cashier_deposits::domain::{
    CashierDepositSourceRef, assert_submittable_status, validate_deposit_candidate_sources,
};
use crate::modules::cashier_deposits::dto::CashierDepositDto;
use crate::modules::cashier_deposits::repo::{lock_sources, reader, writer};
use crate::state::FinanceState;

pub(in crate::modules::cashier_deposits) async fn execute(
    state: &FinanceState,
    id: Uuid,
    actor_id: Uuid,
) -> Result<CashierDepositDto, AppError> {
    let mut tx = state.pool.begin().await?;
    let locked = reader::find_by_id_for_update_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Setoran kasir tidak ditemukan"))?;
    assert_submittable_status(locked.status, !locked.items.is_empty())?;

    let refs: Vec<CashierDepositSourceRef> = locked
        .items
        .iter()
        .map(|item| CashierDepositSourceRef {
            source_type: item.source_type,
            source_id: item.source_id,
        })
        .collect();
    let candidates = lock_sources::lock_candidate_sources_tx(&mut tx, &refs).await?;
    let _ = validate_deposit_candidate_sources(&refs, &candidates, Some(locked.id))?;

    let submitted =
        writer::mark_submitted_tx(&mut tx, locked.id, actor_id, Timestamp::now()).await?;
    tx.commit().await?;

    write_deposit_audit(
        state,
        actor_id,
        "finance-deposits.submit",
        submitted.id,
        json!({
            "depositNumber": submitted.deposit_number,
            "totalAmount": submitted.total_amount,
        }),
    )
    .await;

    let enriched = enrich_cashier_deposit(state, submitted).await?;
    Ok(CashierDepositDto::from(enriched))
}
