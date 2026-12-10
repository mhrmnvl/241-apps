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
        return Err(AppError::Conflict {
            code: None,
            message: "Hanya transaksi kas berstatus DRAFT atau REJECTED yang dapat diubah"
                .to_owned(),
        });
    }
    Ok(())
}

pub fn assert_submittable_status(
    direction: CategoryDirection,
    status: CashTransactionStatus,
) -> Result<(), AppError> {
    if direction != CategoryDirection::Outflow {
        return Err(AppError::Conflict {
            code: None,
            message: "Hanya transaksi OUTFLOW yang dapat diajukan".to_owned(),
        });
    }
    if !matches!(
        status,
        CashTransactionStatus::Draft | CashTransactionStatus::Rejected
    ) {
        return Err(AppError::Conflict {
            code: None,
            message: "Hanya transaksi berstatus DRAFT atau REJECTED yang dapat diajukan".to_owned(),
        });
    }
    Ok(())
}

pub fn assert_approvable_status(
    direction: CategoryDirection,
    status: CashTransactionStatus,
) -> Result<(), AppError> {
    if direction != CategoryDirection::Outflow {
        return Err(AppError::Conflict {
            code: None,
            message: "Hanya transaksi OUTFLOW yang dapat disetujui".to_owned(),
        });
    }
    if status != CashTransactionStatus::PendingApproval {
        return Err(AppError::Conflict {
            code: None,
            message: "Hanya transaksi berstatus PENDING_APPROVAL yang dapat disetujui".to_owned(),
        });
    }
    Ok(())
}

pub fn assert_rejectable_status(status: CashTransactionStatus) -> Result<(), AppError> {
    if status != CashTransactionStatus::PendingApproval {
        return Err(AppError::Conflict {
            code: None,
            message: "Hanya transaksi berstatus PENDING_APPROVAL yang dapat ditolak".to_owned(),
        });
    }
    Ok(())
}

pub fn assert_voidable_status(
    status: CashTransactionStatus,
    journal_entry_id: Option<Uuid>,
) -> Result<Uuid, AppError> {
    match (status, journal_entry_id) {
        (CashTransactionStatus::Approved, Some(id)) => Ok(id),
        _ => Err(AppError::Conflict {
            code: None,
            message: "Hanya transaksi berstatus APPROVED yang dapat dibatalkan".to_owned(),
        }),
    }
}

pub fn assert_not_in_locked_deposit(active: Option<&ActiveDepositRef>) -> Result<(), AppError> {
    if let Some(deposit) = active
        && matches!(
            deposit.status,
            CashierDepositStatus::Submitted | CashierDepositStatus::Received
        )
    {
        return Err(AppError::Conflict {
            code: None,
            message: format!(
                "Transaksi kas sudah masuk setoran {} ({}) dan tidak dapat dibatalkan",
                deposit.deposit_number, deposit.status
            ),
        });
    }
    Ok(())
}

pub fn assert_proof_attachable_status(status: CashTransactionStatus) -> Result<(), AppError> {
    if status == CashTransactionStatus::Voided {
        return Err(AppError::Conflict {
            code: None,
            message: "Tidak dapat melampirkan bukti pada transaksi yang sudah dibatalkan"
                .to_owned(),
        });
    }
    Ok(())
}

pub fn assert_over_budget_confirmed(
    check: &BudgetCheckResult,
    confirm_over_budget: bool,
) -> Result<(), AppError> {
    if check.exceeded && !confirm_over_budget {
        return Err(AppError::conflict(
            "OVER_BUDGET_CONFIRMATION_REQUIRED",
            format!(
                "Pengeluaran melebihi batas anggaran RAPBM (rencana: {}, realisasi: {}, proyeksi: {}, selisih: {}). Konfirmasi dengan confirmOverBudget: true untuk melanjutkan.",
                check.planned_amount.unwrap_or(0),
                check.realized_before,
                check.projected_amount,
                check.overage
            ),
        ));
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
