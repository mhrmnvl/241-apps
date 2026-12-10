use platform_core::error::AppError;
use uuid::Uuid;

use super::enums::PayrollRunStatus;

const APPROVED_TERMINAL_MSG: &str = "The run is already approved. Use an adjustment run instead.";

pub fn assert_recalculate_allowed(status: PayrollRunStatus) -> Result<(), AppError> {
    match status {
        PayrollRunStatus::Draft => Ok(()),
        PayrollRunStatus::Approved => Err(AppError::conflict(
            "APPROVED_TERMINAL",
            APPROVED_TERMINAL_MSG,
        )),
        PayrollRunStatus::Submitted => Err(AppError::conflict(
            "DRAFT_ONLY",
            "Only a DRAFT run can be recalculated",
        )),
    }
}

pub fn assert_submit_allowed(status: PayrollRunStatus) -> Result<(), AppError> {
    match status {
        PayrollRunStatus::Draft => Ok(()),
        PayrollRunStatus::Approved => Err(AppError::conflict(
            "APPROVED_TERMINAL",
            APPROVED_TERMINAL_MSG,
        )),
        PayrollRunStatus::Submitted => Err(AppError::conflict(
            "SUBMIT_FROM_DRAFT",
            "Only a DRAFT run can be submitted",
        )),
    }
}

pub fn assert_approve_allowed(
    status: PayrollRunStatus,
    created_by: Uuid,
    actor_id: Uuid,
) -> Result<(), AppError> {
    match status {
        PayrollRunStatus::Approved => Err(AppError::conflict(
            "APPROVED_TERMINAL",
            APPROVED_TERMINAL_MSG,
        )),
        PayrollRunStatus::Draft => Err(AppError::conflict(
            "APPROVE_FROM_SUBMITTED",
            "Only a SUBMITTED run can be approved",
        )),
        PayrollRunStatus::Submitted => {
            if created_by == actor_id {
                return Err(AppError::forbidden(
                    "A run cannot be approved by the person who created it",
                ));
            }
            Ok(())
        }
    }
}
