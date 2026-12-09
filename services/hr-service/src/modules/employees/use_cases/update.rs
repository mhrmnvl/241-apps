use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{EmployeeDto, UpdateEmployeeInput, validate_update};
use super::super::repo;
use super::enrich_one;
use crate::state::HrState;

pub(crate) async fn execute(
    state: &HrState,
    id: Uuid,
    input: UpdateEmployeeInput,
) -> Result<EmployeeDto, AppError> {
    let validated = validate_update(input)?;
    if repo::queries::find_user_id(&state.pool, id)
        .await?
        .is_none()
    {
        return Err(AppError::not_found("Pegawai tidak ditemukan"));
    }
    if let Some(nip) = validated.nip.value()
        && repo::queries::nip_exists(&state.pool, nip, Some(id)).await?
    {
        return Err(AppError::conflict(
            "EMPLOYEE_NIP_EXISTS",
            "NIP sudah terdaftar",
        ));
    }
    if let Some(nuptk) = validated.nuptk.value()
        && repo::queries::nuptk_exists(&state.pool, nuptk, Some(id)).await?
    {
        return Err(AppError::conflict(
            "EMPLOYEE_NUPTK_EXISTS",
            "NUPTK sudah terdaftar",
        ));
    }
    let record = repo::commands::update(&state.pool, id, &validated).await?;
    enrich_one(state, record).await
}
