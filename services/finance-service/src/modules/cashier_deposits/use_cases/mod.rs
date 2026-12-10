pub(in crate::modules::cashier_deposits) mod create;
pub(in crate::modules::cashier_deposits) mod get;
pub(in crate::modules::cashier_deposits) mod list;
pub(in crate::modules::cashier_deposits) mod receive;
pub(in crate::modules::cashier_deposits) mod reject;
pub(in crate::modules::cashier_deposits) mod submit;
pub(in crate::modules::cashier_deposits) mod unremitted;
pub(in crate::modules::cashier_deposits) mod update;

use std::collections::HashMap;

use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::Value;
use uuid::Uuid;

use crate::modules::cashier_deposits::domain::{
    CashierDepositRow, FALLBACK_STUDENT_NAME, UnremittedCashReceiptRow,
};
use crate::platform::student_lookup::{StudentLookupRef, StudentSearchQuery};
use crate::shared::enums::CashierDepositSourceType;
use crate::state::FinanceState;

const STUDENT_LOOKUP_LIMIT: i64 = 1000;

pub(super) async fn write_deposit_audit(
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
            resource: "finance-deposits".to_owned(),
            resource_id: Some(resource_id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}

async fn load_students_by_user_id_fail_soft(
    state: &FinanceState,
) -> HashMap<Uuid, StudentLookupRef> {
    let query = StudentSearchQuery {
        limit: Some(STUDENT_LOOKUP_LIMIT),
        ..StudentSearchQuery::default()
    };
    match state.student_lookup.search_students(&query).await {
        Ok(rows) => rows.into_iter().map(|row| (row.user_id, row)).collect(),
        Err(err) => {
            tracing::warn!(error = %err, "student lookup failed for cashier deposit enrichment");
            HashMap::new()
        }
    }
}

pub(super) async fn enrich_unremitted_receipts(
    state: &FinanceState,
    mut rows: Vec<UnremittedCashReceiptRow>,
) -> Vec<UnremittedCashReceiptRow> {
    let needs_lookup = rows.iter().any(|row| {
        row.source_type == CashierDepositSourceType::SavingsDeposit
            && row.counterparty_name.trim().is_empty()
            && row.counterparty_user_id.is_some()
    });
    if !needs_lookup {
        return rows;
    }
    let by_user = load_students_by_user_id_fail_soft(state).await;
    for row in &mut rows {
        if row.source_type == CashierDepositSourceType::SavingsDeposit
            && row.counterparty_name.trim().is_empty()
            && let Some(uid) = row.counterparty_user_id
        {
            apply_student_counterparty(
                by_user.get(&uid),
                &mut row.counterparty_name,
                &mut row.counterparty_code,
            );
        }
    }
    rows
}

pub(super) async fn enrich_cashier_deposits(
    state: &FinanceState,
    mut deposits: Vec<CashierDepositRow>,
) -> Vec<CashierDepositRow> {
    let needs_lookup = deposits.iter().any(|dep| {
        dep.items.iter().any(|item| {
            item.source_type == CashierDepositSourceType::SavingsDeposit
                && item.counterparty_name.trim().is_empty()
                && item.counterparty_user_id.is_some()
        })
    });
    if !needs_lookup {
        return deposits;
    }
    let by_user = load_students_by_user_id_fail_soft(state).await;
    for dep in &mut deposits {
        for item in &mut dep.items {
            if item.source_type == CashierDepositSourceType::SavingsDeposit
                && item.counterparty_name.trim().is_empty()
                && let Some(uid) = item.counterparty_user_id
            {
                apply_student_counterparty(
                    by_user.get(&uid),
                    &mut item.counterparty_name,
                    &mut item.counterparty_code,
                );
            }
        }
    }
    deposits
}

pub(super) async fn enrich_cashier_deposit(
    state: &FinanceState,
    deposit: CashierDepositRow,
) -> Result<CashierDepositRow, AppError> {
    enrich_cashier_deposits(state, vec![deposit])
        .await
        .pop()
        .ok_or_else(|| AppError::internal("Setoran kasir gagal dimuat"))
}

fn apply_student_counterparty(
    student: Option<&StudentLookupRef>,
    name_slot: &mut String,
    code_slot: &mut String,
) {
    let resolved_name = student
        .and_then(|s| s.full_name.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(FALLBACK_STUDENT_NAME);
    resolved_name.clone_into(name_slot);
    if let Some(s) = student {
        code_slot.clone_from(&s.nis);
    }
}
