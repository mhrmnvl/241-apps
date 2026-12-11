use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

#[derive(FromRow)]
pub(crate) struct LockedCopy {
    pub id: Uuid,
    pub status: String,
}

pub(crate) struct LockedLoan {
    pub id: Uuid,
    pub copy_id: Uuid,
    pub borrower_user_id: Uuid,
    pub borrower_type: String,
    pub status: String,
    pub due_date: Date,
    pub renewal_count: i16,
}

#[derive(FromRow)]
struct LockedLoanRow {
    id: Uuid,
    copy_id: Uuid,
    borrower_user_id: Uuid,
    borrower_type: String,
    status: String,
    due_date: jiff_sqlx::Date,
    renewal_count: i16,
}

impl From<LockedLoanRow> for LockedLoan {
    fn from(row: LockedLoanRow) -> Self {
        Self {
            id: row.id,
            copy_id: row.copy_id,
            borrower_user_id: row.borrower_user_id,
            borrower_type: row.borrower_type,
            status: row.status,
            due_date: row.due_date.to_jiff(),
            renewal_count: row.renewal_count,
        }
    }
}

pub(crate) async fn lock_borrower(
    tx: &mut Transaction<'_, Postgres>,
    borrower_user_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1::text, 0))")
        .bind(borrower_user_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(crate) async fn lock_copy_by_code(
    tx: &mut Transaction<'_, Postgres>,
    copy_code: &str,
) -> Result<LockedCopy, AppError> {
    let row: Option<LockedCopy> = sqlx::query_as(
        "SELECT id, status
         FROM book_copies
         WHERE copy_code = $1 AND deleted_at IS NULL
         FOR UPDATE",
    )
    .bind(copy_code)
    .fetch_optional(&mut **tx)
    .await?;
    row.ok_or_else(|| AppError::not_found("Eksemplar buku tidak ditemukan"))
}

pub(crate) async fn lock_loan_by_id(
    tx: &mut Transaction<'_, Postgres>,
    loan_id: Uuid,
) -> Result<LockedLoan, AppError> {
    let row: Option<LockedLoanRow> = sqlx::query_as(
        "SELECT id, copy_id, borrower_user_id, borrower_type, status, due_date, renewal_count
         FROM book_loans
         WHERE id = $1
         FOR UPDATE",
    )
    .bind(loan_id)
    .fetch_optional(&mut **tx)
    .await?;
    row.map(LockedLoan::from)
        .ok_or_else(|| AppError::not_found("Data peminjaman tidak ditemukan"))
}

pub(crate) async fn count_active_loans(
    tx: &mut Transaction<'_, Postgres>,
    borrower_user_id: Uuid,
) -> Result<i64, AppError> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM book_loans WHERE borrower_user_id = $1 AND status = 'ACTIVE'",
    )
    .bind(borrower_user_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(count)
}

pub(crate) async fn has_overdue_loan(
    tx: &mut Transaction<'_, Postgres>,
    borrower_user_id: Uuid,
    today: Date,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM book_loans
            WHERE borrower_user_id = $1 AND status = 'ACTIVE' AND due_date < $2
        )",
    )
    .bind(borrower_user_id)
    .bind(today.to_sqlx())
    .fetch_one(&mut **tx)
    .await?;
    Ok(exists)
}

pub(crate) async fn has_unpaid_fine(
    tx: &mut Transaction<'_, Postgres>,
    borrower_user_id: Uuid,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM loan_fines
            WHERE borrower_user_id = $1 AND status = 'UNPAID'
        )",
    )
    .bind(borrower_user_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(exists)
}
