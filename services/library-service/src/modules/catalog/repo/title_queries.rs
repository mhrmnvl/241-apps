use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::catalog::domain::BookTitle;
use crate::modules::catalog::use_cases::manage_titles::ListTitlesFilter;

#[derive(FromRow)]
struct TitleRow {
    id: Uuid,
    category_id: Uuid,
    category_name: String,
    title: String,
    author: String,
    publisher: Option<String>,
    publish_year: Option<i16>,
    isbn: Option<String>,
    ddc_code: Option<String>,
    shelf_location: Option<String>,
    language: String,
    description: Option<String>,
    total_copies: i64,
    available_copies: i64,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl From<TitleRow> for BookTitle {
    fn from(row: TitleRow) -> Self {
        Self {
            id: row.id,
            category_id: row.category_id,
            category_name: row.category_name,
            title: row.title,
            author: row.author,
            publisher: row.publisher,
            publish_year: row.publish_year,
            isbn: row.isbn,
            ddc_code: row.ddc_code,
            shelf_location: row.shelf_location,
            language: row.language,
            description: row.description,
            total_copies: row.total_copies,
            available_copies: row.available_copies,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        }
    }
}

const TITLE_SELECT: &str = "
    SELECT t.id, t.category_id, c.name AS category_name, t.title, t.author,
           t.publisher, t.publish_year, t.isbn, t.ddc_code, t.shelf_location,
           t.language, t.description,
           COUNT(cp.id) AS total_copies,
           COUNT(cp.id) FILTER (WHERE cp.status = 'AVAILABLE') AS available_copies,
           t.created_at, t.updated_at
    FROM book_titles t
    JOIN book_categories c ON c.id = t.category_id
    LEFT JOIN book_copies cp ON cp.title_id = t.id AND cp.deleted_at IS NULL
";

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<BookTitle, AppError> {
    let sql =
        format!("{TITLE_SELECT} WHERE t.id = $1 AND t.deleted_at IS NULL GROUP BY t.id, c.name");
    let row: TitleRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_one(pool)
        .await?;
    Ok(BookTitle::from(row))
}

pub(crate) async fn list_paged(
    pool: &PgPool,
    filter: &ListTitlesFilter,
    page: NormalizedPagination,
) -> Result<(Vec<BookTitle>, i64), AppError> {
    let pattern = filter
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"));

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM book_titles t
         WHERE t.deleted_at IS NULL
           AND ($1::uuid IS NULL OR t.category_id = $1)
           AND ($2::text IS NULL OR t.title ILIKE $2 OR t.author ILIKE $2 OR COALESCE(t.isbn, '') ILIKE $2)
           AND (NOT $3 OR EXISTS (
               SELECT 1 FROM book_copies cp
               WHERE cp.title_id = t.id AND cp.deleted_at IS NULL AND cp.status = 'AVAILABLE'
           ))",
    )
    .bind(filter.category_id)
    .bind(&pattern)
    .bind(filter.available_only)
    .fetch_one(pool)
    .await?;

    let order_col = filter.sort_by.as_sql_column();
    let order_dir = filter.sort_order.as_sql();
    let list_sql = format!(
        "{TITLE_SELECT}
         WHERE t.deleted_at IS NULL
           AND ($1::uuid IS NULL OR t.category_id = $1)
           AND ($2::text IS NULL OR t.title ILIKE $2 OR t.author ILIKE $2 OR COALESCE(t.isbn, '') ILIKE $2)
           AND (NOT $3 OR EXISTS (
               SELECT 1 FROM book_copies cp2
               WHERE cp2.title_id = t.id AND cp2.deleted_at IS NULL AND cp2.status = 'AVAILABLE'
           ))
         GROUP BY t.id, c.name
         ORDER BY {order_col} {order_dir} NULLS LAST, t.id ASC
         LIMIT $4 OFFSET $5"
    );
    let rows: Vec<TitleRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind(filter.category_id)
        .bind(&pattern)
        .bind(filter.available_only)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;
    Ok((rows.into_iter().map(BookTitle::from).collect(), total))
}
