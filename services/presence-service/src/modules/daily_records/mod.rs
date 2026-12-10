pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

pub use domain::{
    ArrivalVerdict, CorrectableField, DailyPresenceRow, PresenceDayStatus, PresenceValueSource,
    UpsertScanCheckInInput,
};

use axum::Router;
use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Tz;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::credentials::PresenceSubjectType;
use crate::state::PresenceState;

pub(crate) fn router() -> Router<PresenceState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<PresenceState> {
    http::bulk_router()
}

pub async fn judge_arrival(
    pool: &PgPool,
    tz: Tz,
    user_id: Uuid,
    date: NaiveDate,
    arrived_at: DateTime<Utc>,
) -> Result<ArrivalVerdict, AppError> {
    use_cases::judge_arrival(pool, tz, user_id, date, arrived_at).await
}

pub async fn judge_departure(
    pool: &PgPool,
    tz: Tz,
    user_id: Uuid,
    date: NaiveDate,
    left_at: DateTime<Utc>,
) -> Result<i32, AppError> {
    use_cases::judge_departure(pool, tz, user_id, date, left_at).await
}

pub async fn find_by_user_and_date(
    pool: &PgPool,
    user_id: Uuid,
    date: NaiveDate,
) -> Result<Option<DailyPresenceRow>, AppError> {
    repo::queries::find_by_user_and_date(pool, user_id, date).await
}

pub async fn find_by_user_and_date_for_update_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    date: NaiveDate,
) -> Result<Option<DailyPresenceRow>, AppError> {
    repo::queries::find_by_user_and_date_for_update_in_tx(tx, user_id, date).await
}

pub async fn upsert_scan_check_in_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: UpsertScanCheckInInput,
) -> Result<DailyPresenceRow, AppError> {
    repo::commands::upsert_scan_check_in_in_tx(tx, input).await
}

pub async fn record_scan_check_out_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    check_out_at: DateTime<Utc>,
    early_leave_minutes: i32,
) -> Result<DailyPresenceRow, AppError> {
    repo::commands::record_scan_check_out_in_tx(tx, id, check_out_at, early_leave_minutes).await
}

pub async fn upsert_leave_day_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    subject_type: PresenceSubjectType,
    date: NaiveDate,
    status: PresenceDayStatus,
    leave_request_id: Uuid,
) -> Result<(), AppError> {
    repo::commands::upsert_leave_day_in_tx(
        tx,
        user_id,
        subject_type,
        date,
        status,
        leave_request_id,
    )
    .await
}
