use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::reference_data::domain::{
    InventoryStatusDto, InventoryStatusKey, default_true, require_trimmed_len,
};
use crate::modules::reference_data::repo;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateStatusInput {
    pub code: String,
    pub name: String,
    #[serde(default = "default_true")]
    pub allow_transactions: bool,
    pub system_key: Option<InventoryStatusKey>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateStatusInput {
    pub code: Option<String>,
    pub name: Option<String>,
    pub allow_transactions: Option<bool>,
    #[serde(default)]
    #[schema(value_type = Option<InventoryStatusKey>)]
    pub system_key: PatchField<InventoryStatusKey>,
}

pub(in crate::modules::reference_data) async fn list(
    pool: &PgPool,
    search: Option<&str>,
) -> Result<Vec<InventoryStatusDto>, AppError> {
    repo::statuses::list(pool, search).await
}

pub(in crate::modules::reference_data) async fn create(
    pool: &PgPool,
    input: CreateStatusInput,
) -> Result<InventoryStatusDto, AppError> {
    let code = require_trimmed_len("statusCode", &input.code, 50)?;
    let name = require_trimmed_len("statusName", &input.name, 50)?;
    repo::statuses::insert(
        pool,
        &code,
        &name,
        input.allow_transactions,
        input.system_key,
    )
    .await
}

pub(in crate::modules::reference_data) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdateStatusInput,
) -> Result<InventoryStatusDto, AppError> {
    let code = input
        .code
        .as_deref()
        .map(|raw| require_trimmed_len("statusCode", raw, 50))
        .transpose()?;
    let name = input
        .name
        .as_deref()
        .map(|raw| require_trimmed_len("statusName", raw, 50))
        .transpose()?;
    repo::statuses::update(
        pool,
        id,
        code.as_deref(),
        name.as_deref(),
        input.allow_transactions,
        &input.system_key,
    )
    .await
}

pub(in crate::modules::reference_data) async fn delete(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    repo::statuses::delete(pool, id).await
}
