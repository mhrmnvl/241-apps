mod commands;
mod queries;

use platform_core::error::AppError;
use sqlx::Row;
use sqlx::postgres::PgRow;

use crate::modules::categories::domain::{LetterLayoutType, TemplateEntitySource};
use crate::modules::templates::domain::LetterTemplate;
use crate::shared::decree::{DecreeSections, parse_optional_decree_sections};

pub(super) use commands::{create, soft_delete, update};
pub(super) use queries::{find_by_id, list};

pub(super) const TEMPLATE_COLS: &str = "id, category_id, name, layout_type, entity_source, \
    default_subject, default_attachment_label, show_recipient_block, default_recipient_html, \
    show_basmalah, show_hijri_date, show_closing_motto, body_html, decree_sections, has_appendix, \
    appendix_title, appendix_html, is_active, created_by_id, updated_by_id, created_at, updated_at";

pub(super) fn serialize_decree_sections(
    sections: Option<&DecreeSections>,
) -> Result<Option<serde_json::Value>, AppError> {
    sections
        .map(serde_json::to_value)
        .transpose()
        .map_err(|err| {
            AppError::internal(format!("failed to serialize the decree structure: {err}"))
        })
}

pub(super) fn map_template(row: &PgRow) -> Result<LetterTemplate, AppError> {
    let raw_layout: String = row.try_get("layout_type")?;
    let raw_source: String = row.try_get("entity_source")?;
    let raw_decree: Option<serde_json::Value> = row.try_get("decree_sections")?;
    Ok(LetterTemplate {
        id: row.try_get("id")?,
        category_id: row.try_get("category_id")?,
        name: row.try_get("name")?,
        layout_type: LetterLayoutType::from_db(&raw_layout)?,
        entity_source: TemplateEntitySource::from_db(&raw_source)?,
        default_subject: row.try_get("default_subject")?,
        default_attachment_label: row.try_get("default_attachment_label")?,
        show_recipient_block: row.try_get("show_recipient_block")?,
        default_recipient_html: row.try_get("default_recipient_html")?,
        show_basmalah: row.try_get("show_basmalah")?,
        show_hijri_date: row.try_get("show_hijri_date")?,
        show_closing_motto: row.try_get("show_closing_motto")?,
        body_html: row.try_get("body_html")?,
        decree_sections: parse_optional_decree_sections(raw_decree)?,
        has_appendix: row.try_get("has_appendix")?,
        appendix_title: row.try_get("appendix_title")?,
        appendix_html: row.try_get("appendix_html")?,
        is_active: row.try_get("is_active")?,
        created_by_id: row.try_get("created_by_id")?,
        updated_by_id: row.try_get("updated_by_id")?,
        created_at: row
            .try_get::<jiff_sqlx::Timestamp, _>("created_at")?
            .to_jiff(),
        updated_at: row
            .try_get::<jiff_sqlx::Timestamp, _>("updated_at")?
            .to_jiff(),
    })
}
