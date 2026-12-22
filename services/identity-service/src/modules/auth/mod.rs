pub mod domain;
pub mod http;
pub mod lockout;
pub mod native_domain;
pub mod oauth_redirect;
pub mod repo;
pub mod session_policy;
pub mod use_cases;

use axum::Router;
use platform_core::error::AppError;
use sqlx::PgPool;

use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    http::router()
}

pub async fn cleanup_expired_records(pool: &PgPool) -> Result<u64, AppError> {
    repo::commands::cleanup_expired_records(pool).await
}
