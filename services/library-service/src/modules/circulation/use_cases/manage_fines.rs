use jiff::ToSpan;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use serde::Deserialize;
use service_kit::error::AppError;
use service_kit::pagination::NormalizedPagination;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::catalog::domain::require_non_empty;
use crate::modules::circulation::domain::{CollectedFines, FineStatus, LoanFine};
use crate::modules::circulation::repo::fines_repo;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct WaiveFineInput {
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct PagedFines {
    pub items: Vec<LoanFine>,
    pub total: i64,
}

pub async fn list_fines(
    pool: &PgPool,
    status: Option<FineStatus>,
    borrower_user_id: Option<Uuid>,
    page: NormalizedPagination,
) -> Result<PagedFines, AppError> {
    let (items, total) = fines_repo::list_paged(pool, status, borrower_user_id, page).await?;
    Ok(PagedFines { items, total })
}

pub async fn collected_fines(
    pool: &PgPool,
    tz: &TimeZone,
    from_date: Date,
    to_date: Date,
) -> Result<CollectedFines, AppError> {
    if from_date > to_date {
        return Err(AppError::bad_request("FROM_DATE_AFTER_TO_DATE"));
    }
    let midnight = |day: Date| {
        tz.to_timestamp(day.at(0, 0, 0, 0))
            .map_err(|_| AppError::bad_request("INVALID_REQUEST").with("field", "fromDate"))
    };
    let next_day = to_date.saturating_add(1.day());
    fines_repo::collected(pool, midnight(from_date)?, midnight(next_day)?).await
}

pub async fn pay_fine(
    pool: &PgPool,
    fine_id: Uuid,
    handled_by_id: Uuid,
) -> Result<LoanFine, AppError> {
    fines_repo::mark_paid(pool, fine_id, handled_by_id).await
}

pub async fn waive_fine(
    pool: &PgPool,
    fine_id: Uuid,
    handled_by_id: Uuid,
    input: WaiveFineInput,
) -> Result<LoanFine, AppError> {
    let reason = require_non_empty(&input.reason, "waiverReason")?;
    fines_repo::mark_waived(pool, fine_id, handled_by_id, &reason).await
}
