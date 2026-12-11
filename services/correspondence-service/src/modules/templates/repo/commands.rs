use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Row, Transaction};
use uuid::Uuid;

use crate::modules::categories;
use crate::modules::categories::domain::{LetterLayoutType, TemplateEntitySource};
use crate::modules::templates::domain::{
    LetterTemplate, UpdateTemplateInput, ValidatedCreateTemplate,
};
use crate::modules::templates::repo::{TEMPLATE_COLS, map_template, serialize_decree_sections};
use crate::shared::decree::{DecreeSections, parse_optional_decree_sections};

const INSERT_TEMPLATE_BODY: &str = "INSERT INTO letter_templates (
        category_id, name, layout_type, entity_source, default_subject,
        default_attachment_label, show_recipient_block, default_recipient_html,
        show_basmalah, show_hijri_date, show_closing_motto, body_html,
        decree_sections, has_appendix, appendix_title, appendix_html,
        is_active, created_by_id, updated_by_id
    ) VALUES (
        $1, $2, $3, $4, $5, $6, $7, $8, $9, $10,
        $11, $12, $13, $14, $15, $16, $17, $18, $19
    )";

const UPDATE_TEMPLATE_BODY: &str = "UPDATE letter_templates
    SET category_id = COALESCE($2, category_id),
        name = COALESCE($3, name),
        layout_type = COALESCE($4, layout_type),
        entity_source = COALESCE($5, entity_source),
        default_subject = COALESCE($6, default_subject),
        default_attachment_label = COALESCE($7, default_attachment_label),
        show_recipient_block = COALESCE($8, show_recipient_block),
        default_recipient_html = CASE WHEN $9 THEN $10 ELSE default_recipient_html END,
        show_basmalah = COALESCE($11, show_basmalah),
        show_hijri_date = COALESCE($12, show_hijri_date),
        show_closing_motto = COALESCE($13, show_closing_motto),
        body_html = COALESCE($14, body_html),
        decree_sections = CASE WHEN $15 THEN $16::jsonb ELSE decree_sections END,
        has_appendix = COALESCE($17, has_appendix),
        appendix_title = CASE WHEN $18 THEN $19 ELSE appendix_title END,
        appendix_html = CASE WHEN $20 THEN $21 ELSE appendix_html END,
        is_active = COALESCE($22, is_active),
        updated_by_id = $23,
        updated_at = now()
    WHERE id = $1 AND deleted_at IS NULL";

async fn lock_template_for_update(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<(LetterLayoutType, Option<DecreeSections>), AppError> {
    let row = sqlx::query(
        "SELECT layout_type, decree_sections
         FROM letter_templates
         WHERE id = $1 AND deleted_at IS NULL
         FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(|| AppError::not_found("Template surat tidak ditemukan"))?;
    let raw_layout: String = row.try_get("layout_type")?;
    let raw_decree: Option<serde_json::Value> = row.try_get("decree_sections")?;
    Ok((
        LetterLayoutType::from_db(&raw_layout)?,
        parse_optional_decree_sections(raw_decree)?,
    ))
}

async fn apply_template_update(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    actor_id: Uuid,
    input: &UpdateTemplateInput,
) -> Result<LetterTemplate, AppError> {
    let decree_json = serialize_decree_sections(input.decree_sections.value())?;
    let sql = format!("{UPDATE_TEMPLATE_BODY} RETURNING {TEMPLATE_COLS}");
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(input.category_id)
        .bind(&input.name)
        .bind(input.layout_type.map(LetterLayoutType::as_db))
        .bind(input.entity_source.map(TemplateEntitySource::as_db))
        .bind(&input.default_subject)
        .bind(&input.default_attachment_label)
        .bind(input.show_recipient_block)
        .bind(input.default_recipient_html.is_changed())
        .bind(input.default_recipient_html.value())
        .bind(input.show_basmalah)
        .bind(input.show_hijri_date)
        .bind(input.show_closing_motto)
        .bind(&input.body_html)
        .bind(input.decree_sections.is_changed())
        .bind(decree_json)
        .bind(input.has_appendix)
        .bind(input.appendix_title.is_changed())
        .bind(input.appendix_title.value())
        .bind(input.appendix_html.is_changed())
        .bind(input.appendix_html.value())
        .bind(input.is_active)
        .bind(actor_id)
        .fetch_one(&mut **tx)
        .await?;
    map_template(&row)
}

pub(in crate::modules::templates) async fn create(
    pool: &PgPool,
    actor_id: Uuid,
    input: &ValidatedCreateTemplate,
) -> Result<LetterTemplate, AppError> {
    let decree_json = serialize_decree_sections(input.decree_sections.as_ref())?;
    let sql = format!("{INSERT_TEMPLATE_BODY} RETURNING {TEMPLATE_COLS}");
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(input.category_id)
        .bind(&input.name)
        .bind(input.layout_type.as_db())
        .bind(input.entity_source.as_db())
        .bind(&input.default_subject)
        .bind(&input.default_attachment_label)
        .bind(input.show_recipient_block)
        .bind(&input.default_recipient_html)
        .bind(input.show_basmalah)
        .bind(input.show_hijri_date)
        .bind(input.show_closing_motto)
        .bind(&input.body_html)
        .bind(decree_json)
        .bind(input.has_appendix)
        .bind(&input.appendix_title)
        .bind(&input.appendix_html)
        .bind(input.is_active)
        .bind(actor_id)
        .bind(actor_id)
        .fetch_one(pool)
        .await?;
    map_template(&row)
}

pub(in crate::modules::templates) async fn update(
    pool: &PgPool,
    id: Uuid,
    actor_id: Uuid,
    input: UpdateTemplateInput,
) -> Result<LetterTemplate, AppError> {
    let mut tx = pool.begin().await?;
    let (existing_layout, existing_sections) = lock_template_for_update(&mut tx, id).await?;
    if let Some(category_id) = input.category_id {
        categories::ensure_active_category_in_tx(&mut tx, category_id).await?;
    }
    let validated = input.validate(existing_layout, existing_sections.as_ref())?;
    let updated = apply_template_update(&mut tx, id, actor_id, &validated).await?;
    tx.commit().await?;
    Ok(updated)
}

pub(in crate::modules::templates) async fn soft_delete(
    pool: &PgPool,
    id: Uuid,
) -> Result<(String, Uuid), AppError> {
    sqlx::query_as(
        "UPDATE letter_templates
         SET deleted_at = now(), is_active = false, updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING name, category_id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::not_found("Template surat tidak ditemukan"))
}
