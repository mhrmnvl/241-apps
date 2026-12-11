mod commands;
mod queries;

use platform_core::error::AppError;
use sqlx::Row;
use sqlx::postgres::PgRow;

use crate::modules::categories::domain::{
    LetterCategory, LetterCategoryWithSequence, LetterLayoutType,
};

pub(super) use commands::{allocate_next_sequence, create, set_sequence, soft_delete, update};
pub(super) use queries::{ensure_active_in_tx, find_by_id, list_with_sequence};

pub(super) const CATEGORY_COLS: &str = "id, name, code, default_layout, number_pattern, \
    sequence_padding, description, is_active, sort_order, created_at, updated_at";

pub(super) fn map_category(row: &PgRow) -> Result<LetterCategory, AppError> {
    let raw_layout: String = row.try_get("default_layout")?;
    Ok(LetterCategory {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        code: row.try_get("code")?,
        default_layout: LetterLayoutType::from_db(&raw_layout)?,
        number_pattern: row.try_get("number_pattern")?,
        sequence_padding: row.try_get("sequence_padding")?,
        description: row.try_get("description")?,
        is_active: row.try_get("is_active")?,
        sort_order: row.try_get("sort_order")?,
        created_at: row
            .try_get::<jiff_sqlx::Timestamp, _>("created_at")?
            .to_jiff(),
        updated_at: row
            .try_get::<jiff_sqlx::Timestamp, _>("updated_at")?
            .to_jiff(),
    })
}

pub(super) fn map_category_with_sequence(
    row: &PgRow,
) -> Result<LetterCategoryWithSequence, AppError> {
    let cat = map_category(row)?;
    Ok(LetterCategoryWithSequence {
        id: cat.id,
        name: cat.name,
        code: cat.code,
        default_layout: cat.default_layout,
        number_pattern: cat.number_pattern,
        sequence_padding: cat.sequence_padding,
        description: cat.description,
        is_active: cat.is_active,
        sort_order: cat.sort_order,
        created_at: cat.created_at,
        updated_at: cat.updated_at,
        sequence_year: row.try_get("sequence_year")?,
        last_number: row.try_get("last_number")?,
    })
}
