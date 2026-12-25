use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use serde::Serialize;
use sqlx::{FromRow, PgPool};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TopBorrowedTitle {
    pub title_id: Uuid,
    pub title: String,
    pub author: String,
    pub borrow_count: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LibraryDashboard {
    pub total_titles: i64,
    pub total_copies: i64,
    pub available_copies: i64,
    pub borrowed_copies: i64,
    pub maintenance_copies: i64,
    pub active_loans: i64,
    pub overdue_loans: i64,
    pub unpaid_fines_count: i64,
    pub unpaid_fines_rupiah: i64,
    pub top_borrowed_titles: Vec<TopBorrowedTitle>,
}

#[derive(FromRow)]
struct CopyCountsRow {
    total: i64,
    available: i64,
    borrowed: i64,
    maintenance: i64,
}

#[derive(FromRow)]
struct LoanCountsRow {
    active_loans: i64,
    overdue_loans: i64,
}

#[derive(FromRow)]
struct FineCountsRow {
    unpaid_fines_count: i64,
    unpaid_fines_rupiah: i64,
}

async fn load_top_titles(pool: &PgPool) -> Result<Vec<TopBorrowedTitle>, AppError> {
    let rows: Vec<TopBorrowedTitle> = sqlx::query_as(
        "SELECT t.id AS title_id, t.title, t.author, COUNT(l.id) AS borrow_count
         FROM book_loans l
         JOIN book_copies cp ON cp.id = l.copy_id
         JOIN book_titles t ON t.id = cp.title_id
         WHERE t.deleted_at IS NULL
         GROUP BY t.id, t.title, t.author
         ORDER BY borrow_count DESC, t.id ASC
         LIMIT 5",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(super) async fn load_dashboard(
    pool: &PgPool,
    today: Date,
) -> Result<LibraryDashboard, AppError> {
    let total_titles: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM book_titles WHERE deleted_at IS NULL")
            .fetch_one(pool)
            .await?;

    let copies: CopyCountsRow = sqlx::query_as(
        "SELECT COUNT(*) AS total,
                COUNT(*) FILTER (WHERE status = 'AVAILABLE') AS available,
                COUNT(*) FILTER (WHERE status = 'BORROWED') AS borrowed,
                COUNT(*) FILTER (WHERE status = 'MAINTENANCE') AS maintenance
         FROM book_copies
         WHERE deleted_at IS NULL",
    )
    .fetch_one(pool)
    .await?;

    let loans: LoanCountsRow = sqlx::query_as(
        "SELECT COUNT(*) AS active_loans,
                COUNT(*) FILTER (WHERE due_date < $1) AS overdue_loans
         FROM book_loans
         WHERE status = 'ACTIVE'",
    )
    .bind(today.to_sqlx())
    .fetch_one(pool)
    .await?;

    let fines: FineCountsRow = sqlx::query_as(
        "SELECT COUNT(*) AS unpaid_fines_count,
                COALESCE(SUM(amount_rupiah), 0)::BIGINT AS unpaid_fines_rupiah
         FROM loan_fines
         WHERE status = 'UNPAID'",
    )
    .fetch_one(pool)
    .await?;

    Ok(LibraryDashboard {
        total_titles,
        total_copies: copies.total,
        available_copies: copies.available,
        borrowed_copies: copies.borrowed,
        maintenance_copies: copies.maintenance,
        active_loans: loans.active_loans,
        overdue_loans: loans.overdue_loans,
        unpaid_fines_count: fines.unpaid_fines_count,
        unpaid_fines_rupiah: fines.unpaid_fines_rupiah,
        top_borrowed_titles: load_top_titles(pool).await?,
    })
}
