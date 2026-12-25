use platform_core::error::AppError;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::reference_data::domain::{
    InventoryConditionDto, default_true, require_trimmed_len,
};
use crate::modules::reference_data::repo;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateConditionInput {
    pub code: String,
    pub name: String,
    #[serde(default = "default_true")]
    pub is_usable: bool,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateConditionInput {
    pub code: Option<String>,
    pub name: Option<String>,
    pub is_usable: Option<bool>,
}

pub(in crate::modules::reference_data) async fn list(
    pool: &PgPool,
    search: Option<&str>,
) -> Result<Vec<InventoryConditionDto>, AppError> {
    repo::conditions::list(pool, search).await
}

pub(in crate::modules::reference_data) async fn create(
    pool: &PgPool,
    input: CreateConditionInput,
) -> Result<InventoryConditionDto, AppError> {
    let code = require_trimmed_len("conditionCode", &input.code, 50)?;
    let name = require_trimmed_len("conditionName", &input.name, 50)?;
    repo::conditions::insert(pool, &code, &name, input.is_usable).await
}

pub(in crate::modules::reference_data) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdateConditionInput,
) -> Result<InventoryConditionDto, AppError> {
    let code = input
        .code
        .as_deref()
        .map(|raw| require_trimmed_len("conditionCode", raw, 50))
        .transpose()?;
    let name = input
        .name
        .as_deref()
        .map(|raw| require_trimmed_len("conditionName", raw, 50))
        .transpose()?;
    repo::conditions::update(pool, id, code.as_deref(), name.as_deref(), input.is_usable).await
}

pub(in crate::modules::reference_data) async fn delete(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    repo::conditions::delete(pool, id).await
}
