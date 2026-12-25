use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::catalog::domain::require_non_empty;
use crate::modules::circulation::domain::{FineStatus, LoanFine};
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
