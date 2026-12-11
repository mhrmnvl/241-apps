use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::categories::domain::{LetterCategory, LetterCategoryWithSequence};
use crate::modules::categories::repo::{CATEGORY_COLS, map_category, map_category_with_sequence};

pub(in crate::modules::categories) async fn list_with_sequence(
    pool: &PgPool,
    year: i32,
    include_inactive: bool,
) -> Result<Vec<LetterCategoryWithSequence>, AppError> {
    let rows = sqlx::query(
        "SELECT c.id, c.name, c.code, c.default_layout, c.number_pattern, c.sequence_padding,
                c.description, c.is_active, c.sort_order, c.created_at, c.updated_at,
                $1::int AS sequence_year, COALESCE(s.last_number, 0) AS last_number
         FROM letter_categories c
         LEFT JOIN letter_sequence_counters s
           ON s.category_id = c.id AND s.year = $1
         WHERE c.deleted_at IS NULL
           AND ($2::bool OR c.is_active = true)
         ORDER BY c.sort_order ASC, c.name ASC, c.id ASC",
    )
    .bind(year)
    .bind(include_inactive)
    .fetch_all(pool)
    .await?;
    rows.iter().map(map_category_with_sequence).collect()
}

pub(in crate::modules::categories) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<LetterCategory>, AppError> {
    let sql = format!(
        "SELECT {CATEGORY_COLS} FROM letter_categories WHERE id = $1 AND deleted_at IS NULL"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.as_ref().map(map_category).transpose()
}

pub(in crate::modules::categories) async fn ensure_active_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<(), AppError> {
    let found: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM letter_categories WHERE id = $1 AND deleted_at IS NULL FOR SHARE",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    if found.is_none() {
        return Err(AppError::not_found("Kategori surat tidak ditemukan"));
    }
    Ok(())
}
