use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::{enrich_cashier_deposit, write_deposit_audit};
use crate::modules::cashier_deposits::domain::{
    CashierDepositSourceRef, checked_sum_rupiah, normalize_deposit_items,
    validate_deposit_candidate_sources, validate_optional_note,
};
use crate::modules::cashier_deposits::dto::{CashierDepositDto, CreateCashierDepositRequest};
use crate::modules::cashier_deposits::repo::{
    CreateDepositRepoInput, DepositItemRepoInput, lock_sources, writer,
};
use crate::modules::ledger::next_document_number_tx;
use crate::shared::enums::DocPrefix;
use crate::state::FinanceState;

pub(in crate::modules::cashier_deposits) async fn execute(
    state: &FinanceState,
    req: CreateCashierDepositRequest,
    actor_id: Uuid,
) -> Result<CashierDepositDto, AppError> {
    let raw_refs: Vec<CashierDepositSourceRef> = req.items.into_iter().map(Into::into).collect();
    let items = normalize_deposit_items(&raw_refs)?;
    let note = validate_optional_note(req.note.as_deref())?;

    let mut tx = state.pool.begin().await?;
    let candidates = lock_sources::lock_candidate_sources_tx(&mut tx, &items).await?;
    let resolved = validate_deposit_candidate_sources(&items, &candidates, None)?;
    let deposit_number = next_document_number_tx(&mut tx, DocPrefix::Str, req.deposit_date).await?;
    let total_amount = checked_sum_rupiah(resolved.iter().map(|c| c.amount))?;

    let repo_input = CreateDepositRepoInput {
        id: Uuid::new_v4(),
        deposit_number,
        deposit_date: req.deposit_date,
        submitted_by_id: actor_id,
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
    let created = writer::create_draft_tx(&mut tx, &repo_input).await?;
    tx.commit().await?;

    write_deposit_audit(
        state,
        actor_id,
        "finance-deposits.create",
        created.id,
        json!({
            "depositNumber": created.deposit_number,
            "depositDate": created.deposit_date.to_string(),
            "totalAmount": created.total_amount,
            "itemCount": created.items.len(),
        }),
    )
    .await;

    let enriched = enrich_cashier_deposit(state, created).await?;
    Ok(CashierDepositDto::from(enriched))
}
