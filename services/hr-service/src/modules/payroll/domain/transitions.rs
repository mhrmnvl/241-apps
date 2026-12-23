use platform_core::error::AppError;
use uuid::Uuid;

use super::enums::PayrollRunStatus;

const APPROVED_TERMINAL_MSG: &str =
    "Penggajian sudah disetujui. Buat penggajian penyesuaian untuk mengubahnya.";

pub fn assert_recalculate_allowed(status: PayrollRunStatus) -> Result<(), AppError> {
    match status {
        PayrollRunStatus::Draft => Ok(()),
        PayrollRunStatus::Approved => Err(AppError::conflict(
            "APPROVED_TERMINAL",
            APPROVED_TERMINAL_MSG,
        )),
        PayrollRunStatus::Submitted => Err(AppError::conflict(
            "DRAFT_ONLY",
            "Hanya penggajian berstatus Draf yang dapat dihitung ulang",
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
            "Hanya penggajian berstatus Draf yang dapat diajukan",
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
            "Hanya penggajian yang sudah diajukan yang dapat disetujui",
        )),
        PayrollRunStatus::Submitted => {
            if created_by == actor_id {
                return Err(AppError::forbidden(
                    "Penggajian tidak dapat disetujui oleh pembuatnya sendiri",
                ));
            }
            Ok(())
        }
    }
}
