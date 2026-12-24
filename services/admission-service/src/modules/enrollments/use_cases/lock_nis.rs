use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments::domain::dto_nis::{LockNisRequest, NisLockDto};
use crate::modules::enrollments::repo;
use crate::state::AdmissionState;
use platform_core::audit_log::audit;

pub(in crate::modules::enrollments) async fn lock_nis(
    state: &AdmissionState,
    locked_by_id: Uuid,
    req: LockNisRequest,
) -> Result<NisLockDto, AppError> {
    let locked_at = repo::lock_nis(&state.pool, req.academic_year_id, locked_by_id)
        .await?
        .ok_or_else(|| AppError::conflict("NIS_LOCKED"))?;
    let actor = locked_by_id.to_string();
    let ay_str = req.academic_year_id.to_string();
    audit(
        state.audit_log.as_ref(),
        Some(actor),
        "admission-enrollments.lock-nis",
        Some(ay_str),
        None,
    )
    .await;
    Ok(NisLockDto {
        academic_year_id: req.academic_year_id,
        locked_at,
        locked_by_id,
    })
}
