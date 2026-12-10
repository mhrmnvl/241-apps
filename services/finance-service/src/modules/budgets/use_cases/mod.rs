pub(super) mod approve;
pub(super) mod check_outflow;
pub(super) mod create;
pub(super) mod export_realization;
pub(super) mod get;
pub(super) mod list;
pub(super) mod realization;
pub(super) mod revise;
pub(super) mod update;

use std::collections::{HashMap, HashSet};

use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::Value;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::budgets::domain::{
    BudgetLineDraftInput, NormalizedBudgetLineInput, validate_resolved_budget_lines,
};
use crate::modules::budgets::repo::BudgetLineWriteInput;
use crate::modules::funds::{find_category_by_id_tx, find_funds_by_ids_tx};
use crate::state::FinanceState;

pub(super) async fn validate_and_normalize_lines_tx(
    tx: &mut Transaction<'_, Postgres>,
    lines: &[BudgetLineDraftInput],
) -> Result<Vec<NormalizedBudgetLineInput>, AppError> {
    let fund_ids: Vec<Uuid> = lines
        .iter()
        .map(|line| line.fund_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let category_ids: Vec<Uuid> = lines
        .iter()
        .map(|line| line.category_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    let fund_rows = find_funds_by_ids_tx(&mut **tx, &fund_ids).await?;
    let funds_by_id: HashMap<Uuid, _> = fund_rows.into_iter().map(|fund| (fund.id, fund)).collect();

    let mut categories_by_id = HashMap::with_capacity(category_ids.len());
    for category_id in category_ids {
        if let Some(category) = find_category_by_id_tx(&mut **tx, category_id).await? {
            categories_by_id.insert(category.id, category);
        }
    }

    validate_resolved_budget_lines(lines, &funds_by_id, &categories_by_id)
}

pub(super) fn to_write_lines(
    normalized: Vec<NormalizedBudgetLineInput>,
) -> Vec<BudgetLineWriteInput> {
    normalized
        .into_iter()
        .map(|line| BudgetLineWriteInput {
            id: Uuid::new_v4(),
            fund_id: line.fund_id,
            category_id: line.category_id,
            planned_amount: line.planned_amount,
            note: line.note,
        })
        .collect()
}

pub(super) async fn write_budget_audit(
    state: &FinanceState,
    actor_id: Uuid,
    action: &str,
    resource_id: Uuid,
    metadata: Value,
) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_id.to_string()),
            action: action.to_owned(),
            resource: "finance-budgets".to_owned(),
            resource_id: Some(resource_id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
