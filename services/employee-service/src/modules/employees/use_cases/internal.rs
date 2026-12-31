use service_kit::error::AppError;
use service_kit::ids::check_batch;
use sqlx::PgPool;
use uuid::Uuid;

use super::super::domain::{
    EmployeeDirectoryDto, EmployeeExistsDto, EmployeeIdByUserDto, EmployeeNumbersDto,
    EmployeeRefDto, build_directory,
};
use super::super::repo;

pub(in crate::modules::employees) async fn directory(
    pool: &PgPool,
) -> Result<Vec<EmployeeDirectoryDto>, AppError> {
    let employees = repo::internal_queries::list_refs(pool).await?;
    let positions = repo::internal_queries::list_active_positions(pool).await?;
    Ok(build_directory(employees, positions))
}

pub(in crate::modules::employees) async fn by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<EmployeeRefDto>, AppError> {
    check_batch(ids.len())?;
    repo::internal_queries::list_refs_by_ids(pool, ids).await
}

pub(in crate::modules::employees) async fn numbers_by_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<EmployeeNumbersDto, AppError> {
    repo::internal_queries::find_numbers_by_user_id(pool, user_id).await
}

pub(in crate::modules::employees) async fn by_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<EmployeeIdByUserDto, AppError> {
    let employee_id = repo::internal_queries::find_employee_id_by_user_id(pool, user_id).await?;
    Ok(EmployeeIdByUserDto { employee_id })
}

pub(in crate::modules::employees) async fn exists(
    pool: &PgPool,
    id: Uuid,
) -> Result<EmployeeExistsDto, AppError> {
    let exists = repo::internal_queries::employee_exists(pool, id).await?;
    Ok(EmployeeExistsDto { exists })
}
