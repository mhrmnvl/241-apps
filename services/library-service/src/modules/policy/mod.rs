pub mod domain;
pub(crate) mod http;
mod repo;

use axum::Router;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::policy::domain::{BorrowerType, LibraryPolicy, UpdatePolicyInput};
use crate::state::LibraryState;

pub(crate) fn router() -> Router<LibraryState> {
    http::router()
}

pub async fn list_policies(pool: &PgPool) -> Result<Vec<LibraryPolicy>, AppError> {
    repo::find_all(pool).await
}

pub async fn get_policy(
    pool: &PgPool,
    borrower_type: BorrowerType,
) -> Result<LibraryPolicy, AppError> {
    repo::find_one(pool, borrower_type).await
}

pub async fn get_policy_tx(
    tx: &mut Transaction<'_, Postgres>,
    borrower_type: BorrowerType,
) -> Result<LibraryPolicy, AppError> {
    repo::find_one(&mut **tx, borrower_type).await
}

pub async fn update_policy(
    pool: &PgPool,
    borrower_type: BorrowerType,
    input: UpdatePolicyInput,
    updated_by_id: Uuid,
) -> Result<LibraryPolicy, AppError> {
    input.validate()?;
    repo::update_one(pool, borrower_type, &input, updated_by_id).await
}
