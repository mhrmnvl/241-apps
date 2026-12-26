pub mod domain;
pub(crate) mod http;
pub(crate) mod import_export_dto;
mod repo;
mod use_cases;

use axum::Router;
use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::students::domain::StudentIssueRef;
use crate::state::StudentState;

pub use http::StudentsApi;

pub fn router() -> Router<StudentState> {
    http::router()
}

pub fn upload_router() -> Router<StudentState> {
    http::upload_router()
}

pub fn bulk_router() -> Router<StudentState> {
    http::bulk_router()
}

pub async fn find_student_id_by_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    repo::identity_read::find_student_id_by_user(pool, user_id).await
}

pub async fn list_refs_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<StudentIssueRef>, AppError> {
    repo::identity_read::list_refs_by_ids(pool, ids).await
}
