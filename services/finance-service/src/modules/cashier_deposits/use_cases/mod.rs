pub(in crate::modules::cashier_deposits) mod create;
pub(in crate::modules::cashier_deposits) mod get;
pub(in crate::modules::cashier_deposits) mod list;
pub(in crate::modules::cashier_deposits) mod receive;
pub(in crate::modules::cashier_deposits) mod reject;
pub(in crate::modules::cashier_deposits) mod submit;
pub(in crate::modules::cashier_deposits) mod unremitted;
pub(in crate::modules::cashier_deposits) mod update;

use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::Value;
use uuid::Uuid;

use crate::modules::cashier_deposits::domain::{CashierDepositRow, UnremittedCashReceiptRow};
use crate::platform::student_lookup::{StudentLookupRef, find_students_fail_soft};
use crate::shared::enums::CashierDepositSourceType;
use crate::state::FinanceState;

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

pub(super) async fn enrich_unremitted_receipts(
    state: &FinanceState,
    mut rows: Vec<UnremittedCashReceiptRow>,
) -> Vec<UnremittedCashReceiptRow> {
    let unnamed: Vec<Uuid> = rows
        .iter()
        .filter(|row| {
            row.source_type == CashierDepositSourceType::SavingsDeposit
                && row.counterparty_name.trim().is_empty()
        })
        .filter_map(|row| row.counterparty_user_id)
        .collect();
    if unnamed.is_empty() {
        return rows;
    }
    let by_user = find_students_fail_soft(&*state.student_lookup, &unnamed).await;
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
    let unnamed: Vec<Uuid> = deposits
        .iter()
        .flat_map(|dep| &dep.items)
        .filter(|item| {
            item.source_type == CashierDepositSourceType::SavingsDeposit
                && item.counterparty_name.trim().is_empty()
        })
        .filter_map(|item| item.counterparty_user_id)
        .collect();
    if unnamed.is_empty() {
        return deposits;
    }
    let by_user = find_students_fail_soft(&*state.student_lookup, &unnamed).await;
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
        .ok_or_else(|| AppError::internal("Cashier deposit could not be loaded"))
}

fn apply_student_counterparty(
    student: Option<&StudentLookupRef>,
    name_slot: &mut String,
    code_slot: &mut String,
) {
    let Some(student) = student else {
        return;
    };
    if let Some(name) = student.full_name.as_deref() {
        name.trim().clone_into(name_slot);
    }
    code_slot.clone_from(&student.nis);
}
