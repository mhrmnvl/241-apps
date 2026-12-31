use service_kit::error::AppError;
use sqlx::PgPool;

use crate::modules::catalog::dto::PublicTitleDto;

const MAX_PUBLIC_TITLES: i64 = 100;

pub(crate) async fn list_newest(pool: &PgPool) -> Result<Vec<PublicTitleDto>, AppError> {
    let rows = sqlx::query_as(
        "SELECT t.title, t.author, c.name AS category,
                bool_or(cp.status = 'AVAILABLE') AS available
         FROM book_titles t
         JOIN book_categories c ON c.id = t.category_id
         JOIN book_copies cp ON cp.title_id = t.id
              AND cp.deleted_at IS NULL AND cp.status <> 'RETIRED'
         WHERE t.deleted_at IS NULL
         GROUP BY t.id, c.name
         ORDER BY t.created_at DESC, t.id
         LIMIT $1",
    )
    .bind(MAX_PUBLIC_TITLES)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}
