use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::repo::{self, ComponentUpdateParams};
use super::{CreateSalaryComponentInput, SalaryComponentDto, UpdateSalaryComponentInput};
use crate::modules::payroll::domain::{
    validate_component_code, validate_component_driver, validate_component_name,
};
use crate::modules::payroll::error::PayrollHttpError;

pub(super) async fn list(
    pool: &PgPool,
    include_inactive: bool,
) -> Result<Vec<SalaryComponentDto>, AppError> {
    repo::list(pool, include_inactive).await
}

pub(super) async fn create(
    pool: &PgPool,
    input: CreateSalaryComponentInput,
) -> Result<SalaryComponentDto, PayrollHttpError> {
    let code = validate_component_code(&input.code)?;
    let name = validate_component_name(&input.name)?;
    validate_component_driver(input.comp_type, input.driver)?;
    repo::insert(pool, &code, &name, input.comp_type, input.driver).await
}

pub(super) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdateSalaryComponentInput,
) -> Result<SalaryComponentDto, PayrollHttpError> {
    let code = input
        .code
        .as_deref()
        .map(validate_component_code)
        .transpose()?;
    let name = input
        .name
        .as_deref()
        .map(validate_component_name)
        .transpose()?;
    repo::update(
        pool,
        id,
        ComponentUpdateParams {
            code,
            name,
            comp_type: input.comp_type,
            driver: input.driver,
            is_active: input.is_active,
        },
    )
    .await
}

pub(super) async fn delete(pool: &PgPool, id: Uuid) -> Result<SalaryComponentDto, AppError> {
    repo::soft_delete(pool, id).await
}
