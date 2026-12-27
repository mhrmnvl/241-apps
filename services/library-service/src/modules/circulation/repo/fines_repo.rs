use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use service_kit::error::AppError;
use service_kit::pagination::NormalizedPagination;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::circulation::domain::{CollectedFines, FineReason, FineStatus, LoanFine};

#[derive(FromRow)]
struct FineRow {
    id: Uuid,
    loan_id: Uuid,
    borrower_user_id: Uuid,
    reason: String,
    overdue_days: i32,
    amount_rupiah: i64,
    status: String,
    paid_at: Option<jiff_sqlx::Timestamp>,
    waived_at: Option<jiff_sqlx::Timestamp>,
    waive_reason: Option<String>,
    handled_by_id: Option<Uuid>,
    created_at: jiff_sqlx::Timestamp,
}

impl TryFrom<FineRow> for LoanFine {
    type Error = AppError;

    fn try_from(row: FineRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            loan_id: row.loan_id,
            borrower_user_id: row.borrower_user_id,
            reason: FineReason::from_db(&row.reason)?,
            overdue_days: row.overdue_days,
            amount_rupiah: row.amount_rupiah,
            status: FineStatus::from_db(&row.status)?,
            paid_at: row.paid_at.map(jiff_sqlx::Timestamp::to_jiff),
            waived_at: row.waived_at.map(jiff_sqlx::Timestamp::to_jiff),
            waive_reason: row.waive_reason,
            handled_by_id: row.handled_by_id,
            handled_by_name: None,
            created_at: row.created_at.to_jiff(),
        })
    }
}

pub(crate) async fn insert_fine(
    tx: &mut Transaction<'_, Postgres>,
    loan_id: Uuid,
    borrower_user_id: Uuid,
    reason: FineReason,
    overdue_days: i32,
    amount_rupiah: i64,
) -> Result<LoanFine, AppError> {
    let row: FineRow = sqlx::query_as(
        "INSERT INTO loan_fines (loan_id, borrower_user_id, reason, overdue_days, amount_rupiah, status)
         VALUES ($1, $2, $3, $4, $5, 'UNPAID')
         RETURNING id, loan_id, borrower_user_id, reason, overdue_days, amount_rupiah,
                   status, paid_at, waived_at, waive_reason, handled_by_id, created_at",
    )
    .bind(loan_id)
    .bind(borrower_user_id)
    .bind(reason.as_db())
    .bind(overdue_days)
    .bind(amount_rupiah)
    .fetch_one(&mut **tx)
    .await?;
    LoanFine::try_from(row)
}

pub(crate) async fn list_paged(
    pool: &PgPool,
    status: Option<FineStatus>,
    borrower_user_id: Option<Uuid>,
    page: NormalizedPagination,
) -> Result<(Vec<LoanFine>, i64), AppError> {
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM loan_fines
         WHERE ($1::text IS NULL OR status = $1)
           AND ($2::uuid IS NULL OR borrower_user_id = $2)",
    )
    .bind(status.map(FineStatus::as_db))
    .bind(borrower_user_id)
    .fetch_one(pool)
    .await?;

    let rows: Vec<FineRow> = sqlx::query_as(
        "SELECT id, loan_id, borrower_user_id, reason, overdue_days, amount_rupiah,
                status, paid_at, waived_at, waive_reason, handled_by_id, created_at
         FROM loan_fines
         WHERE ($1::text IS NULL OR status = $1)
           AND ($2::uuid IS NULL OR borrower_user_id = $2)
         ORDER BY created_at DESC, id ASC
         LIMIT $3 OFFSET $4",
    )
    .bind(status.map(FineStatus::as_db))
    .bind(borrower_user_id)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(pool)
    .await?;
    let items = rows
        .into_iter()
        .map(LoanFine::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((items, total))
}

pub(crate) async fn collected(
    pool: &PgPool,
    from: Timestamp,
    before: Timestamp,
) -> Result<CollectedFines, AppError> {
    let (fine_count, total_rupiah) = sqlx::query_as(
        "SELECT COUNT(*), COALESCE(SUM(amount_rupiah), 0)::BIGINT
         FROM loan_fines
         WHERE status = 'PAID' AND paid_at >= $1 AND paid_at < $2",
    )
    .bind(from.to_sqlx())
    .bind(before.to_sqlx())
    .fetch_one(pool)
    .await?;
    Ok(CollectedFines {
        fine_count,
        total_rupiah,
    })
}

pub(crate) async fn mark_paid(
    pool: &PgPool,
    fine_id: Uuid,
    handled_by_id: Uuid,
) -> Result<LoanFine, AppError> {
    let row: Option<FineRow> = sqlx::query_as(
        "UPDATE loan_fines
         SET status = 'PAID', paid_at = now(), handled_by_id = $2, updated_at = now()
         WHERE id = $1 AND status = 'UNPAID'
         RETURNING id, loan_id, borrower_user_id, reason, overdue_days, amount_rupiah,
                   status, paid_at, waived_at, waive_reason, handled_by_id, created_at",
    )
    .bind(fine_id)
    .bind(handled_by_id)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::conflict("FINE_NOT_UNPAID"))?;
    LoanFine::try_from(row)
}

pub(crate) async fn mark_waived(
    pool: &PgPool,
    fine_id: Uuid,
    handled_by_id: Uuid,
    reason: &str,
) -> Result<LoanFine, AppError> {
    let row: Option<FineRow> = sqlx::query_as(
        "UPDATE loan_fines
         SET status = 'WAIVED', waived_at = now(), waive_reason = $3,
             handled_by_id = $2, updated_at = now()
         WHERE id = $1 AND status = 'UNPAID'
         RETURNING id, loan_id, borrower_user_id, reason, overdue_days, amount_rupiah,
                   status, paid_at, waived_at, waive_reason, handled_by_id, created_at",
    )
    .bind(fine_id)
    .bind(handled_by_id)
    .bind(reason)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::conflict("FINE_NOT_UNPAID"))?;
    LoanFine::try_from(row)
}
