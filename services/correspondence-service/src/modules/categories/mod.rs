pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::categories::domain::LetterCategory;
use crate::state::CorrespondenceState;

pub fn router() -> Router<CorrespondenceState> {
    http::router()
}

pub async fn find_category_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<LetterCategory>, AppError> {
    repo::find_by_id(pool, id).await
}

pub(crate) async fn ensure_active_category_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<(), AppError> {
    repo::ensure_active_in_tx(tx, id).await
}

pub async fn allocate_next_sequence(
    tx: &mut Transaction<'_, Postgres>,
    category_id: Uuid,
    year: i32,
) -> Result<i32, AppError> {
    repo::allocate_next_sequence(tx, category_id, year).await
}
