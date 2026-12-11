use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::circulation::domain::{BookLoan, LoanStatus, ReturnCondition};
use crate::modules::circulation::use_cases::list_loans::ListLoansFilter;
use crate::modules::policy::domain::BorrowerType;

#[derive(FromRow)]
pub(crate) struct LoanRow {
    pub id: Uuid,
    pub copy_id: Uuid,
    pub copy_code: String,
    pub title_id: Uuid,
    pub title: String,
    pub author: String,
    pub borrower_user_id: Uuid,
    pub borrower_type: String,
    pub status: String,
    pub borrowed_at: jiff_sqlx::Timestamp,
    pub due_date: jiff_sqlx::Date,
    pub returned_at: Option<jiff_sqlx::Timestamp>,
    pub return_condition: Option<String>,
    pub renewal_count: i16,
    pub issued_by_user_id: Uuid,
    pub returned_by_user_id: Option<Uuid>,
    pub notes: Option<String>,
}

impl LoanRow {
    pub(crate) fn into_domain(self, today: Date) -> Result<BookLoan, AppError> {
        let status = LoanStatus::from_db(&self.status)?;
        let due_date = self.due_date.to_jiff();
        let is_overdue = status == LoanStatus::Active && due_date < today;
        let return_condition = self
            .return_condition
            .as_deref()
            .map(ReturnCondition::from_db)
            .transpose()?;
        Ok(BookLoan {
            id: self.id,
            copy_id: self.copy_id,
            copy_code: self.copy_code,
            title_id: self.title_id,
            title: self.title,
            author: self.author,
            borrower_user_id: self.borrower_user_id,
            borrower_type: BorrowerType::from_db(&self.borrower_type)?,
            status,
            is_overdue,
            borrowed_at: self.borrowed_at.to_jiff(),
            due_date,
            returned_at: self.returned_at.map(jiff_sqlx::Timestamp::to_jiff),
            return_condition,
            renewal_count: self.renewal_count,
            issued_by_user_id: self.issued_by_user_id,
            returned_by_user_id: self.returned_by_user_id,
            notes: self.notes,
        })
    }
}

const LOAN_SELECT: &str = "
    SELECT l.id, l.copy_id, cp.copy_code, t.id AS title_id, t.title, t.author,
           l.borrower_user_id, l.borrower_type, l.status, l.borrowed_at, l.due_date,
           l.returned_at, l.return_condition, l.renewal_count,
           l.issued_by_user_id, l.returned_by_user_id, l.notes
    FROM book_loans l
    JOIN book_copies cp ON cp.id = l.copy_id
    JOIN book_titles t ON t.id = cp.title_id
";

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid, today: Date) -> Result<BookLoan, AppError> {
    let sql = format!("{LOAN_SELECT} WHERE l.id = $1");
    let row: LoanRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_one(pool)
        .await?;
    row.into_domain(today)
}

pub(crate) async fn find_active_id_by_copy_code(
    pool: &PgPool,
    copy_code: &str,
) -> Result<Uuid, AppError> {
    let loan_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT l.id
         FROM book_loans l
         JOIN book_copies cp ON cp.id = l.copy_id
         WHERE cp.copy_code = $1 AND cp.deleted_at IS NULL AND l.status = 'ACTIVE'",
    )
    .bind(copy_code)
    .fetch_optional(pool)
    .await?;
    loan_id.ok_or_else(|| AppError::not_found("Tidak ada pinjaman aktif untuk kode eksemplar ini"))
}

async fn count_filtered(
    pool: &PgPool,
    filter: &ListLoansFilter,
    today: Date,
    pattern: Option<&str>,
) -> Result<i64, AppError> {
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM book_loans l
         JOIN book_copies cp ON cp.id = l.copy_id
         JOIN book_titles t ON t.id = cp.title_id
         WHERE ($1::text IS NULL OR l.status = $1)
           AND (NOT $2 OR (l.status = 'ACTIVE' AND l.due_date < $3))
           AND ($4::uuid IS NULL OR l.borrower_user_id = $4)
           AND ($5::text IS NULL OR l.borrower_type = $5)
           AND ($6::text IS NULL OR t.title ILIKE $6 OR t.author ILIKE $6 OR cp.copy_code ILIKE $6)",
    )
    .bind(filter.status.map(LoanStatus::as_db))
    .bind(filter.overdue_only)
    .bind(today.to_sqlx())
    .bind(filter.borrower_user_id)
    .bind(filter.borrower_type.map(BorrowerType::as_db))
    .bind(pattern)
    .fetch_one(pool)
    .await?;
    Ok(total)
}

pub(crate) async fn list_paged(
    pool: &PgPool,
    filter: &ListLoansFilter,
    today: Date,
    page: NormalizedPagination,
) -> Result<(Vec<BookLoan>, i64), AppError> {
    let pattern = filter
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"));

    let total = count_filtered(pool, filter, today, pattern.as_deref()).await?;
    let order_col = filter.sort_by.as_sql_column();
    let order_dir = filter.sort_order.as_sql();
    let sql = format!(
        "{LOAN_SELECT}
         WHERE ($1::text IS NULL OR l.status = $1)
           AND (NOT $2 OR (l.status = 'ACTIVE' AND l.due_date < $3))
           AND ($4::uuid IS NULL OR l.borrower_user_id = $4)
           AND ($5::text IS NULL OR l.borrower_type = $5)
           AND ($6::text IS NULL OR t.title ILIKE $6 OR t.author ILIKE $6 OR cp.copy_code ILIKE $6)
         ORDER BY {order_col} {order_dir}, l.id ASC
         LIMIT $7 OFFSET $8"
    );
    let rows: Vec<LoanRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(filter.status.map(LoanStatus::as_db))
        .bind(filter.overdue_only)
        .bind(today.to_sqlx())
        .bind(filter.borrower_user_id)
        .bind(filter.borrower_type.map(BorrowerType::as_db))
        .bind(&pattern)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;
    let items = rows
        .into_iter()
        .map(|row| row.into_domain(today))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((items, total))
}
