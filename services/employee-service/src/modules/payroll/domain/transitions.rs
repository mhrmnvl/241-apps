use platform_core::error::AppError;
use uuid::Uuid;

use super::enums::PayrollRunStatus;

pub fn assert_recalculate_allowed(status: PayrollRunStatus) -> Result<(), AppError> {
    match status {
        PayrollRunStatus::Draft => Ok(()),
        PayrollRunStatus::Approved => Err(AppError::conflict("APPROVED_TERMINAL")),
        PayrollRunStatus::Submitted => Err(AppError::conflict("DRAFT_ONLY")),
    }
}

pub fn assert_submit_allowed(status: PayrollRunStatus) -> Result<(), AppError> {
    match status {
        PayrollRunStatus::Draft => Ok(()),
        PayrollRunStatus::Approved => Err(AppError::conflict("APPROVED_TERMINAL")),
        PayrollRunStatus::Submitted => Err(AppError::conflict("SUBMIT_FROM_DRAFT")),
    }
}

pub fn assert_approve_allowed(
    status: PayrollRunStatus,
    created_by_id: Uuid,
    actor_id: Uuid,
) -> Result<(), AppError> {
    match status {
        PayrollRunStatus::Approved => Err(AppError::conflict("APPROVED_TERMINAL")),
        PayrollRunStatus::Draft => Err(AppError::conflict("APPROVE_FROM_SUBMITTED")),
        PayrollRunStatus::Submitted => {
            if created_by_id == actor_id {
                return Err(AppError::forbidden("OWN_PAYROLL_APPROVAL"));
            }
            Ok(())
        }
    }
}
