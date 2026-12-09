use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::{Executor, FromRow, PgPool, Postgres};
use uuid::Uuid;

use crate::modules::policy::domain::{BorrowerType, LibraryPolicy, UpdatePolicyInput};

#[derive(FromRow)]
struct PolicyRow {
    borrower_type: String,
    max_active_loans: i16,
    loan_duration_days: i16,
    max_renewals: i16,
    renewal_duration_days: i16,
    daily_fine_rupiah: i64,
    block_borrow_on_overdue: bool,
    block_borrow_on_unpaid_fine: bool,
    updated_at: DateTime<Utc>,
    updated_by_user_id: Option<Uuid>,
}

impl TryFrom<PolicyRow> for LibraryPolicy {
    type Error = AppError;

    fn try_from(row: PolicyRow) -> Result<Self, Self::Error> {
        Ok(Self {
            borrower_type: BorrowerType::from_db(&row.borrower_type)?,
            max_active_loans: row.max_active_loans,
            loan_duration_days: row.loan_duration_days,
            max_renewals: row.max_renewals,
            renewal_duration_days: row.renewal_duration_days,
            daily_fine_rupiah: row.daily_fine_rupiah,
            block_borrow_on_overdue: row.block_borrow_on_overdue,
            block_borrow_on_unpaid_fine: row.block_borrow_on_unpaid_fine,
            updated_at: row.updated_at,
            updated_by_user_id: row.updated_by_user_id,
        })
    }
}

pub(super) async fn find_all(pool: &PgPool) -> Result<Vec<LibraryPolicy>, AppError> {
    let rows: Vec<PolicyRow> = sqlx::query_as(
        "SELECT borrower_type, max_active_loans, loan_duration_days, max_renewals,
                renewal_duration_days, daily_fine_rupiah, block_borrow_on_overdue,
                block_borrow_on_unpaid_fine, updated_at, updated_by_user_id
         FROM library_policies
         ORDER BY borrower_type ASC",
    )
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(LibraryPolicy::try_from).collect()
}

pub(super) async fn find_one<'e, E>(
    executor: E,
    borrower_type: BorrowerType,
) -> Result<LibraryPolicy, AppError>
where
    E: Executor<'e, Database = Postgres>,
{
    let row: PolicyRow = sqlx::query_as(
        "SELECT borrower_type, max_active_loans, loan_duration_days, max_renewals,
                renewal_duration_days, daily_fine_rupiah, block_borrow_on_overdue,
                block_borrow_on_unpaid_fine, updated_at, updated_by_user_id
         FROM library_policies
         WHERE borrower_type = $1",
    )
    .bind(borrower_type.as_db())
    .fetch_one(executor)
    .await?;
    LibraryPolicy::try_from(row)
}

pub(super) async fn update_one(
    pool: &PgPool,
    borrower_type: BorrowerType,
    input: &UpdatePolicyInput,
    updated_by: Uuid,
) -> Result<LibraryPolicy, AppError> {
    let row: PolicyRow = sqlx::query_as(
        "UPDATE library_policies
         SET max_active_loans = $2,
             loan_duration_days = $3,
             max_renewals = $4,
             renewal_duration_days = $5,
             daily_fine_rupiah = $6,
             block_borrow_on_overdue = $7,
             block_borrow_on_unpaid_fine = $8,
             updated_at = now(),
             updated_by_user_id = $9
         WHERE borrower_type = $1
         RETURNING borrower_type, max_active_loans, loan_duration_days, max_renewals,
                   renewal_duration_days, daily_fine_rupiah, block_borrow_on_overdue,
                   block_borrow_on_unpaid_fine, updated_at, updated_by_user_id",
    )
    .bind(borrower_type.as_db())
    .bind(input.max_active_loans)
    .bind(input.loan_duration_days)
    .bind(input.max_renewals)
    .bind(input.renewal_duration_days)
    .bind(input.daily_fine_rupiah)
    .bind(input.block_borrow_on_overdue)
    .bind(input.block_borrow_on_unpaid_fine)
    .bind(updated_by)
    .fetch_one(pool)
    .await?;
    LibraryPolicy::try_from(row)
}
