use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments::domain::dto_nis::{LockNisRequest, NisLockDto};
use crate::modules::enrollments::repo;
use crate::shared::audit::record_audit;
use crate::state::AdmissionState;

pub(in crate::modules::enrollments) async fn lock_nis(
    state: &AdmissionState,
    locked_by_id: Uuid,
    req: LockNisRequest,
) -> Result<NisLockDto, AppError> {
    let locked_at = repo::lock_nis(&state.pool, req.academic_year_id, locked_by_id)
        .await?
        .ok_or_else(|| AppError::conflict("NIS_LOCKED", "NIS tahun ajaran ini sudah dikunci"))?;
    let actor = locked_by_id.to_string();
    let ay_str = req.academic_year_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.enrollment.lock_nis",
        "admission_nis_locks",
        Some(&ay_str),
        None,
    )
    .await;
    Ok(NisLockDto {
        academic_year_id: req.academic_year_id,
        locked_at,
        locked_by_id,
    })
}
