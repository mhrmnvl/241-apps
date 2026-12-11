use platform_core::error::AppError;
use sqlx::postgres::PgRow;
use sqlx::{Postgres, Row, Transaction};
use uuid::Uuid;

use crate::modules::categories::domain::{LetterCategory, LetterLayoutType};
use crate::modules::signers::domain::CorrespondenceSigner;

fn map_category(row: &PgRow) -> Result<LetterCategory, AppError> {
    let layout_raw: String = row.try_get("default_layout")?;
    Ok(LetterCategory {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        code: row.try_get("code")?,
        default_layout: LetterLayoutType::from_db(&layout_raw)?,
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

fn map_signer(row: &PgRow) -> Result<CorrespondenceSigner, AppError> {
    Ok(CorrespondenceSigner {
        id: row.try_get("id")?,
        employee_id: row.try_get("employee_id")?,
        user_id: row.try_get("user_id")?,
        name: row.try_get("name")?,
        title: row.try_get("title")?,
        nip: row.try_get("nip")?,
        signature_storage_key: row.try_get("signature_storage_key")?,
        is_default: row.try_get("is_default")?,
        is_active: row.try_get("is_active")?,
        created_at: row
            .try_get::<jiff_sqlx::Timestamp, _>("created_at")?
            .to_jiff(),
        updated_at: row
            .try_get::<jiff_sqlx::Timestamp, _>("updated_at")?
            .to_jiff(),
    })
}

pub(in crate::modules::outgoing) async fn find_category_for_share(
    tx: &mut Transaction<'_, Postgres>,
    category_id: Uuid,
) -> Result<LetterCategory, AppError> {
    let row = sqlx::query(
        "SELECT id, name, code, default_layout, number_pattern, sequence_padding,
                description, is_active, sort_order, created_at, updated_at
         FROM letter_categories
         WHERE id = $1 AND deleted_at IS NULL
         FOR SHARE",
    )
    .bind(category_id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(|| AppError::not_found("Kategori surat tidak ditemukan"))?;
    map_category(&row)
}

pub(in crate::modules::outgoing) async fn ensure_template_exists_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    template_id: Uuid,
) -> Result<(), AppError> {
    let found: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM letter_templates WHERE id = $1 AND deleted_at IS NULL")
            .bind(template_id)
            .fetch_optional(&mut **tx)
            .await?;
    if found.is_none() {
        return Err(AppError::not_found("Template surat tidak ditemukan"));
    }
    Ok(())
}

pub(in crate::modules::outgoing) async fn find_signer_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    signer_id: Uuid,
) -> Result<Option<CorrespondenceSigner>, AppError> {
    let row = sqlx::query(
        "SELECT id, employee_id, user_id, name, title, nip, signature_storage_key,
                is_default, is_active, created_at, updated_at
         FROM correspondence_signers
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(signer_id)
    .fetch_optional(&mut **tx)
    .await?;
    row.as_ref().map(map_signer).transpose()
}

pub(in crate::modules::outgoing) async fn find_active_signer_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    signer_id: Uuid,
) -> Result<Option<CorrespondenceSigner>, AppError> {
    let row = sqlx::query(
        "SELECT id, employee_id, user_id, name, title, nip, signature_storage_key,
                is_default, is_active, created_at, updated_at
         FROM correspondence_signers
         WHERE id = $1 AND deleted_at IS NULL AND is_active = true",
    )
    .bind(signer_id)
    .fetch_optional(&mut **tx)
    .await?;
    row.as_ref().map(map_signer).transpose()
}
