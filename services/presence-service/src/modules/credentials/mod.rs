pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

pub use domain::{CredentialLookup, CredentialStatus, PresenceSubjectType};

use axum::Router;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::state::PresenceState;

pub(crate) fn router() -> Router<PresenceState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<PresenceState> {
    http::bulk_router()
}

pub async fn find_by_code(pool: &PgPool, code: &str) -> Result<Option<CredentialLookup>, AppError> {
    repo::queries::find_by_code(pool, code).await
}

pub async fn find_active_subject_type(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<PresenceSubjectType>, AppError> {
    repo::queries::find_active_subject_type(pool, user_id).await
}

pub async fn was_valid_on_date(
    pool: &PgPool,
    user_id: Uuid,
    date: Date,
    tz: &TimeZone,
) -> Result<bool, AppError> {
    repo::queries::was_valid_on_date(pool, user_id, date, tz).await
}

pub async fn list_active_roster_user_ids(
    pool: &PgPool,
    subject_type: PresenceSubjectType,
    user_id_filter: Option<Uuid>,
) -> Result<Vec<Uuid>, AppError> {
    repo::queries::list_active_roster_user_ids(pool, subject_type, user_id_filter).await
}

pub async fn count_active_holders(
    pool: &PgPool,
    subject_type: PresenceSubjectType,
) -> Result<i64, AppError> {
    repo::queries::count_active_holders(pool, subject_type).await
}
