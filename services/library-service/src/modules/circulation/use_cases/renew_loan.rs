use jiff::ToSpan;
use jiff::tz::TimeZone;
use platform_core::error::AppError;
use platform_core::time::today_jakarta;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::circulation::domain::{BookLoan, LoanStatus};
use crate::modules::circulation::repo::{commands, locks, queries};
use crate::modules::policy::domain::BorrowerType;
use crate::modules::policy::get_policy_tx;

pub async fn renew_loan(pool: &PgPool, tz: &TimeZone, loan_id: Uuid) -> Result<BookLoan, AppError> {
    let today = today_jakarta(tz);
    let mut tx = pool.begin().await?;
    let locked = locks::lock_loan_by_id(&mut tx, loan_id).await?;
    if locked.status != LoanStatus::Active.as_db() {
        return Err(AppError::conflict(
            "LOAN_NOT_ACTIVE",
            "Peminjaman sudah tidak aktif",
        ));
    }
    if today > locked.due_date {
        return Err(AppError::conflict(
            "LOAN_OVERDUE_CANNOT_RENEW",
            "Peminjaman terlambat tidak dapat diperpanjang",
        ));
    }
    let borrower_type = BorrowerType::from_db(&locked.borrower_type)?;
    let policy = get_policy_tx(&mut tx, borrower_type).await?;
    if locked.renewal_count >= policy.max_renewals {
        return Err(AppError::conflict(
            "RENEWAL_LIMIT_REACHED",
            "Batas maksimal perpanjangan sudah tercapai",
        ));
    }
    let base_date = locked.due_date.max(today);
    let new_due = base_date.saturating_add(policy.renewal_duration_days.days());
    commands::update_renewal(&mut tx, locked.id, new_due).await?;
    tx.commit().await?;

    queries::find_by_id(pool, loan_id, today).await
}
