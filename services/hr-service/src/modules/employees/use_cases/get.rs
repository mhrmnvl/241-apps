use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::EmployeeDto;
use super::super::repo;
use super::enrich_one;
use crate::state::HrState;

pub(crate) async fn by_id(state: &HrState, id: Uuid) -> Result<EmployeeDto, AppError> {
    let record = repo::queries::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Pegawai tidak ditemukan"))?;
    enrich_one(state, record).await
}

pub(crate) async fn by_user_id(state: &HrState, user_id: Uuid) -> Result<EmployeeDto, AppError> {
    let record = repo::queries::find_by_user_id(&state.pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("Akun ini tidak terhubung dengan data pegawai"))?;
    enrich_one(state, record).await
}
