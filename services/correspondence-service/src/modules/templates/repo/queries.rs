use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::categories::domain::LetterLayoutType;
use crate::modules::templates::domain::{LetterTemplate, ListTemplatesFilter};
use crate::modules::templates::repo::{TEMPLATE_COLS, map_template};

fn ilike_pattern(raw: &str) -> String {
    let escaped = raw
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

pub(in crate::modules::templates) async fn list(
    pool: &PgPool,
    filter: &ListTemplatesFilter,
) -> Result<Vec<LetterTemplate>, AppError> {
    let search_pattern = filter.search.as_deref().map(ilike_pattern);
    let sql = format!(
        "SELECT {TEMPLATE_COLS}
         FROM letter_templates
         WHERE deleted_at IS NULL
           AND ($1::uuid IS NULL OR category_id = $1)
           AND ($2::varchar IS NULL OR layout_type = $2)
           AND ($3::bool OR is_active = true)
           AND (
               $4::text IS NULL
               OR name ILIKE $4 ESCAPE '\\'
               OR default_subject ILIKE $4 ESCAPE '\\'
           )
         ORDER BY name ASC, id ASC"
    );
    let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(filter.category_id)
        .bind(filter.layout_type.map(LetterLayoutType::as_db))
        .bind(filter.include_inactive)
        .bind(&search_pattern)
        .fetch_all(pool)
        .await?;
    rows.iter().map(map_template).collect()
}

pub(in crate::modules::templates) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<LetterTemplate>, AppError> {
    let sql = format!(
        "SELECT {TEMPLATE_COLS} FROM letter_templates WHERE id = $1 AND deleted_at IS NULL"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.as_ref().map(map_template).transpose()
}
