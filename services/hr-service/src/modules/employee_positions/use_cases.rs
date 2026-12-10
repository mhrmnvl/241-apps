use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::{
    CreateEmployeePositionInput, EmployeePositionDto, UpdateEmployeePositionInput, validate_create,
    validate_update,
};
use super::repo;

pub(super) async fn list(
    pool: &PgPool,
    employee_id: Uuid,
) -> Result<Vec<EmployeePositionDto>, AppError> {
    repo::list_by_employee(pool, employee_id).await
}

pub(super) async fn assign(
    pool: &PgPool,
    employee_id: Uuid,
    input: &CreateEmployeePositionInput,
) -> Result<EmployeePositionDto, AppError> {
    let validated = validate_create(input)?;
    repo::insert(pool, employee_id, validated).await
}

pub(super) async fn update(
    pool: &PgPool,
    employee_id: Uuid,
    id: Uuid,
    input: &UpdateEmployeePositionInput,
) -> Result<EmployeePositionDto, AppError> {
    let validated = validate_update(input)?;
    repo::update(pool, employee_id, id, validated).await
}

pub(super) async fn remove(pool: &PgPool, employee_id: Uuid, id: Uuid) -> Result<(), AppError> {
    repo::soft_delete(pool, employee_id, id).await
}
