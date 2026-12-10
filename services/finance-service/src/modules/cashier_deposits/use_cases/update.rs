use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::{enrich_cashier_deposit, write_deposit_audit};
use crate::modules::cashier_deposits::domain::{
    CashierDepositSourceRef, assert_editable_status, checked_sum_rupiah, normalize_deposit_items,
    validate_deposit_candidate_sources, validate_optional_note,
};
use crate::modules::cashier_deposits::dto::{CashierDepositDto, UpdateCashierDepositRequest};
use crate::modules::cashier_deposits::repo::{
    DepositItemRepoInput, UpdateDepositRepoInput, lock_sources, reader, writer,
};
use crate::state::FinanceState;

pub(in crate::modules::cashier_deposits) async fn execute(
    state: &FinanceState,
    id: Uuid,
    req: UpdateCashierDepositRequest,
    actor_id: Uuid,
) -> Result<CashierDepositDto, AppError> {
    let raw_refs: Vec<CashierDepositSourceRef> = req.items.into_iter().map(Into::into).collect();
    let items = normalize_deposit_items(&raw_refs)?;
    let note = validate_optional_note(req.note.as_deref())?;

    let mut tx = state.pool.begin().await?;
    let locked = reader::find_by_id_for_update_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Setoran kasir tidak ditemukan"))?;
    assert_editable_status(locked.status)?;

    let candidates = lock_sources::lock_candidate_sources_tx(&mut tx, &items).await?;
    let resolved = validate_deposit_candidate_sources(&items, &candidates, Some(locked.id))?;
    let total_amount = checked_sum_rupiah(resolved.iter().map(|c| c.amount))?;

    let repo_input = UpdateDepositRepoInput {
        id: locked.id,
        deposit_date: req.deposit_date,
        total_amount,
        note,
        items: resolved
            .into_iter()
            .map(|c| DepositItemRepoInput {
                id: Uuid::new_v4(),
                source_type: c.source_type,
                source_id: c.source_id,
                amount: c.amount,
            })
            .collect(),
    };
    let updated = writer::update_draft_tx(&mut tx, &repo_input).await?;
    tx.commit().await?;

    write_deposit_audit(
        state,
        actor_id,
        "finance-deposits.update",
        updated.id,
        json!({
            "depositNumber": updated.deposit_number,
            "depositDate": updated.deposit_date.to_string(),
            "totalAmount": updated.total_amount,
            "itemCount": updated.items.len(),
        }),
    )
    .await;

    let enriched = enrich_cashier_deposit(state, updated).await?;
    Ok(CashierDepositDto::from(enriched))
}
