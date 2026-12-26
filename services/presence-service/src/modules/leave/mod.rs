pub mod domain;
pub(crate) mod dto;
pub(crate) mod http;
mod repo;
mod use_cases;

pub use domain::{LeaveBalanceRow, LeaveRequestStatus, LeaveTreatment};

use axum::Router;
use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::state::PresenceState;

pub(crate) fn router() -> Router<PresenceState> {
    http::router()
}

pub async fn find_balances_for_user(
    pool: &PgPool,
    user_id: Uuid,
    year: i32,
) -> Result<Vec<LeaveBalanceRow>, AppError> {
    repo::balances::find_balances_for_user(pool, user_id, year).await
}

pub async fn count_pending_requests(pool: &PgPool) -> Result<i64, AppError> {
    repo::requests::count_pending_requests(pool).await
}
