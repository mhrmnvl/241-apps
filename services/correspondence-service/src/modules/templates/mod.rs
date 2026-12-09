pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::templates::domain::LetterTemplate;
use crate::state::CorrespondenceState;

pub fn router() -> Router<CorrespondenceState> {
    http::router()
}

pub async fn find_template_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<LetterTemplate>, AppError> {
    repo::find_by_id(pool, id).await
}
