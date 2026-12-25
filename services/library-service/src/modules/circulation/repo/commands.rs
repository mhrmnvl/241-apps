use jiff::Timestamp;
use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::catalog::domain::{CopyCondition, CopyStatus};
use crate::modules::circulation::domain::{LoanStatus, ReturnCondition};
use crate::modules::policy::domain::BorrowerType;

pub(crate) struct NewLoanRecord<'a> {
    pub copy_id: Uuid,
    pub borrower_user_id: Uuid,
    pub borrower_type: BorrowerType,
    pub borrowed_at: Timestamp,
    pub due_date: Date,
    pub issued_by_id: Uuid,
    pub notes: Option<&'a str>,
}

pub(crate) async fn insert_loan(
    tx: &mut Transaction<'_, Postgres>,
    record: NewLoanRecord<'_>,
) -> Result<Uuid, AppError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO book_loans
            (copy_id, borrower_user_id, borrower_type, status, borrowed_at, due_date, issued_by_id, notes)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING id",
    )
    .bind(record.copy_id)
    .bind(record.borrower_user_id)
    .bind(record.borrower_type.as_db())
    .bind(LoanStatus::Active.as_db())
    .bind(record.borrowed_at.to_sqlx())
    .bind(record.due_date.to_sqlx())
    .bind(record.issued_by_id)
    .bind(record.notes)
    .fetch_one(&mut **tx)
    .await?;
    Ok(id)
}

pub(crate) async fn update_copy_state(
    tx: &mut Transaction<'_, Postgres>,
    copy_id: Uuid,
    status: CopyStatus,
    condition: Option<CopyCondition>,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE book_copies
         SET status = $2,
             condition = COALESCE($3, condition),
             updated_at = now()
         WHERE id = $1",
    )
    .bind(copy_id)
    .bind(status.as_db())
    .bind(condition.map(CopyCondition::as_db))
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn mark_returned(
    tx: &mut Transaction<'_, Postgres>,
    loan_id: Uuid,
    returned_at: Timestamp,
    return_condition: ReturnCondition,
    returned_by_id: Uuid,
    notes: Option<&str>,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE book_loans
         SET status = $2,
             returned_at = $3,
             return_condition = $4,
             returned_by_id = $5,
             notes = COALESCE($6, notes),
             updated_at = now()
         WHERE id = $1",
    )
    .bind(loan_id)
    .bind(LoanStatus::Returned.as_db())
    .bind(returned_at.to_sqlx())
    .bind(return_condition.as_db())
    .bind(returned_by_id)
    .bind(notes)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn update_renewal(
    tx: &mut Transaction<'_, Postgres>,
    loan_id: Uuid,
    new_due_date: Date,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE book_loans
         SET due_date = $2, renewal_count = renewal_count + 1, updated_at = now()
         WHERE id = $1",
    )
    .bind(loan_id)
    .bind(new_due_date.to_sqlx())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn mark_lost_row(
    tx: &mut Transaction<'_, Postgres>,
    loan_id: Uuid,
    handled_by_id: Uuid,
    notes: Option<&str>,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE book_loans
         SET status = $2, returned_by_id = $3, notes = COALESCE($4, notes), updated_at = now()
         WHERE id = $1",
    )
    .bind(loan_id)
    .bind(LoanStatus::Lost.as_db())
    .bind(handled_by_id)
    .bind(notes)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
