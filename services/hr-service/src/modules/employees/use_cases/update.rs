use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{
    EmployeeDto, EmployeeRecord, UpdateEmployeeInput, ValidatedUpdateEmployee, validate_update,
};
use super::super::repo;
use super::enrich_one;
use crate::state::HrState;

pub(crate) async fn validate_and_check(
    state: &HrState,
    id: Uuid,
    input: UpdateEmployeeInput,
) -> Result<ValidatedUpdateEmployee, AppError> {
    let validated = validate_update(input)?;
    if repo::queries::find_user_id(&state.pool, id)
        .await?
        .is_none()
    {
        return Err(AppError::not_found("Pegawai tidak ditemukan"));
    }
    if let Some(et_id) = validated.employment_type_id
        && !repo::queries::employment_type_exists(&state.pool, et_id).await?
    {
        return Err(AppError::not_found("Jenis kepegawaian tidak ditemukan"));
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
    Ok(validated)
}

pub(crate) async fn apply_without_enrich(
    state: &HrState,
    id: Uuid,
    validated: &ValidatedUpdateEmployee,
) -> Result<EmployeeRecord, AppError> {
    repo::commands::update(&state.pool, id, validated).await
}

pub(crate) async fn execute(
    state: &HrState,
    id: Uuid,
    input: UpdateEmployeeInput,
) -> Result<EmployeeDto, AppError> {
    let validated = validate_and_check(state, id, input).await?;
    let record = apply_without_enrich(state, id, &validated).await?;
    enrich_one(state, record).await
}
