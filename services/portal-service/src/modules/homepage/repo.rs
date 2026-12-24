use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::domain::HomepageSectionRecord;

#[derive(FromRow)]
struct HomepageSectionDbRow {
    id: Uuid,
    key: String,
    item_count: i32,
    is_enabled: bool,
    display_order: i32,
}

impl HomepageSectionDbRow {
    fn into_record(self) -> HomepageSectionRecord {
        HomepageSectionRecord {
            id: self.id,
            key: self.key,
            item_count: self.item_count,
            is_enabled: self.is_enabled,
            display_order: self.display_order,
        }
    }
}

pub(crate) async fn list_sections(pool: &PgPool) -> Result<Vec<HomepageSectionRecord>, AppError> {
    let rows: Vec<HomepageSectionDbRow> = sqlx::query_as(
        "SELECT id, key, item_count, is_enabled, display_order
         FROM portal_homepage_sections
         ORDER BY display_order ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(HomepageSectionDbRow::into_record)
        .collect())
}

pub(crate) async fn list_enabled_sections(
    pool: &PgPool,
) -> Result<Vec<HomepageSectionRecord>, AppError> {
    let rows: Vec<HomepageSectionDbRow> = sqlx::query_as(
        "SELECT id, key, item_count, is_enabled, display_order
         FROM portal_homepage_sections
         WHERE is_enabled = TRUE
         ORDER BY display_order ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(HomepageSectionDbRow::into_record)
        .collect())
}

pub(crate) async fn update_section(
    pool: &PgPool,
    key: &str,
    item_count: Option<i32>,
    is_enabled: Option<bool>,
    display_order: Option<i32>,
) -> Result<Option<HomepageSectionRecord>, AppError> {
    let row: Option<HomepageSectionDbRow> = sqlx::query_as(
        "UPDATE portal_homepage_sections
         SET item_count = COALESCE($2, item_count),
             is_enabled = COALESCE($3, is_enabled),
             display_order = COALESCE($4, display_order),
             updated_at = now()
         WHERE key = $1
         RETURNING id, key, item_count, is_enabled, display_order",
    )
    .bind(key)
    .bind(item_count)
    .bind(is_enabled)
    .bind(display_order)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(HomepageSectionDbRow::into_record))
}
