pub mod domain;
pub(crate) mod http;
pub(crate) mod people;
mod repo;
mod use_cases;

use axum::Router;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::signers::domain::CorrespondenceSigner;
use crate::state::CorrespondenceState;

pub use http::UploadSignerSignatureForm;

pub fn router() -> Router<CorrespondenceState> {
    http::router()
}

pub fn upload_router() -> Router<CorrespondenceState> {
    http::upload_router()
}

pub async fn find_signer_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<CorrespondenceSigner>, AppError> {
    repo::find_by_id(pool, id).await
}
