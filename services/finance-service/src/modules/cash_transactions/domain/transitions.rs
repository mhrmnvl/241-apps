use platform_core::error::AppError;
use serde_json::{Map, Value, json};
use uuid::Uuid;

use super::model::ActiveDepositRef;
use crate::modules::budgets::BudgetCheckResult;
use crate::shared::enums::{CashTransactionStatus, CashierDepositStatus, CategoryDirection};

pub fn assert_editable_status(status: CashTransactionStatus) -> Result<(), AppError> {
    if !matches!(
        status,
        CashTransactionStatus::Draft | CashTransactionStatus::Rejected
    ) {
        return Err(AppError::conflict("CASH_TRANSACTION_NOT_EDITABLE"));
    }
    Ok(())
}

pub fn assert_submittable_status(
    direction: CategoryDirection,
    status: CashTransactionStatus,
) -> Result<(), AppError> {
    if direction != CategoryDirection::Outflow {
        return Err(AppError::conflict("ONLY_OUTFLOW_CAN_BE_SUBMITTED"));
    }
    if !matches!(
        status,
        CashTransactionStatus::Draft | CashTransactionStatus::Rejected
    ) {
        return Err(AppError::conflict("CASH_TRANSACTION_NOT_SUBMITTABLE"));
    }
    Ok(())
}

pub fn assert_approvable_status(
    direction: CategoryDirection,
    status: CashTransactionStatus,
) -> Result<(), AppError> {
    if direction != CategoryDirection::Outflow {
        return Err(AppError::conflict("ONLY_OUTFLOW_CAN_BE_APPROVED"));
    }
    if status != CashTransactionStatus::PendingApproval {
        return Err(AppError::conflict("CASH_TRANSACTION_NOT_PENDING"));
    }
    Ok(())
}

pub fn assert_rejectable_status(status: CashTransactionStatus) -> Result<(), AppError> {
    if status != CashTransactionStatus::PendingApproval {
        return Err(AppError::conflict("CASH_TRANSACTION_NOT_PENDING"));
    }
    Ok(())
}

pub fn assert_voidable_status(
    status: CashTransactionStatus,
    journal_entry_id: Option<Uuid>,
) -> Result<Uuid, AppError> {
    match (status, journal_entry_id) {
        (CashTransactionStatus::Approved, Some(id)) => Ok(id),
        _ => Err(AppError::conflict("CASH_TRANSACTION_NOT_VOIDABLE")),
    }
}

pub fn assert_not_in_locked_deposit(active: Option<&ActiveDepositRef>) -> Result<(), AppError> {
    if let Some(deposit) = active
        && matches!(
            deposit.status,
            CashierDepositStatus::Submitted | CashierDepositStatus::Received
        )
    {
        return Err(AppError::conflict("CASH_TRANSACTION_DEPOSITED")
            .with("depositNumber", &deposit.deposit_number)
            .with("status", deposit.status));
    }
    Ok(())
}

pub fn assert_proof_attachable_status(status: CashTransactionStatus) -> Result<(), AppError> {
    if status == CashTransactionStatus::Voided {
        return Err(AppError::conflict("CASH_TRANSACTION_ALREADY_VOIDED"));
    }
    Ok(())
}

pub fn assert_over_budget_confirmed(
    check: &BudgetCheckResult,
    confirm_over_budget: bool,
) -> Result<(), AppError> {
    if check.exceeded && !confirm_over_budget {
        return Err(AppError::conflict("OVER_BUDGET_CONFIRMATION_REQUIRED")
            .with("planned", check.planned_amount.unwrap_or(0))
            .with("realized", check.realized_before)
            .with("projected", check.projected_amount)
            .with("overage", check.overage));
    }
    Ok(())
}

pub fn over_budget_audit_fields(check: Option<&BudgetCheckResult>) -> Option<Map<String, Value>> {
    let check = check.filter(|c| c.exceeded)?;
    let mut map = Map::new();
    map.insert("budgetPlanId".to_owned(), json!(check.budget_plan_id));
    map.insert("budgetLineId".to_owned(), json!(check.budget_line_id));
    map.insert(
        "plannedAmount".to_owned(),
        json!(check.planned_amount.unwrap_or(0)),
    );
    map.insert("realizedBefore".to_owned(), json!(check.realized_before));
    map.insert("projectedAmount".to_owned(), json!(check.projected_amount));
    map.insert("overageAmount".to_owned(), json!(check.overage));
    Some(map)
}
