use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::attachments::lock_active_attachment_in_tx;
use crate::modules::letters::domain::{LetterAssetKind, UpdateLetterSettingsInput};
use crate::modules::letters::repo::LetterSettingsRecord;

const SETTINGS_COLS: &str = "
    id, institution_code, academic_year_code, number_pattern, default_city,
    arabic_institution_name, institution_title, address_lines, phone, email,
    accreditation_bar, closing_motto_arabic, logo_attachment_id, stamp_attachment_id,
    updated_by_user_id, updated_at
";

pub(in crate::modules::letters) async fn get_settings(
    pool: &PgPool,
) -> Result<LetterSettingsRecord, AppError> {
    let sql =
        format!("SELECT {SETTINGS_COLS} FROM counseling_letter_settings WHERE key = 'default'");
    let row: Option<LetterSettingsRecord> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_optional(pool)
        .await?;
    row.ok_or_else(|| AppError::not_found("Pengaturan kop surat tidak ditemukan"))
}

pub(in crate::modules::letters) async fn update_settings(
    pool: &PgPool,
    actor_uuid: Uuid,
    input: &UpdateLetterSettingsInput,
) -> Result<LetterSettingsRecord, AppError> {
    let sql = format!(
        "UPDATE counseling_letter_settings
         SET institution_code = $1,
             academic_year_code = $2,
             number_pattern = $3,
             default_city = $4,
             arabic_institution_name = $5,
             institution_title = $6,
             address_lines = $7,
             phone = $8,
             email = $9,
             accreditation_bar = $10,
             closing_motto_arabic = $11,
             updated_by_user_id = $12,
             updated_at = now()
         WHERE key = 'default'
         RETURNING {SETTINGS_COLS}"
    );
    let row: Option<LetterSettingsRecord> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(&input.institution_code)
        .bind(&input.academic_year_code)
        .bind(&input.number_pattern)
        .bind(&input.default_city)
        .bind(&input.arabic_institution_name)
        .bind(&input.institution_title)
        .bind(&input.address_lines)
        .bind(&input.phone)
        .bind(&input.email)
        .bind(&input.accreditation_bar)
        .bind(&input.closing_motto_arabic)
        .bind(actor_uuid)
        .fetch_optional(pool)
        .await?;
    row.ok_or_else(|| AppError::not_found("Pengaturan kop surat tidak ditemukan"))
}

pub(in crate::modules::letters) async fn update_asset(
    pool: &PgPool,
    kind: LetterAssetKind,
    attachment_id: Uuid,
    actor_uuid: Uuid,
) -> Result<(LetterSettingsRecord, Option<Uuid>), AppError> {
    let mut tx = pool.begin().await?;
    let current: Option<(Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
        "SELECT logo_attachment_id, stamp_attachment_id
         FROM counseling_letter_settings
         WHERE key = 'default'
         FOR UPDATE",
    )
    .fetch_optional(&mut *tx)
    .await?;
    let (old_logo, old_stamp) =
        current.ok_or_else(|| AppError::not_found("Pengaturan kop surat tidak ditemukan"))?;
    lock_active_attachment_in_tx(&mut tx, attachment_id).await?;
    let (column, old_id) = match kind {
        LetterAssetKind::Logo => ("logo_attachment_id", old_logo),
        LetterAssetKind::Stamp => ("stamp_attachment_id", old_stamp),
    };
    let sql = format!(
        "UPDATE counseling_letter_settings
         SET {column} = $1, updated_by_user_id = $2, updated_at = now()
         WHERE key = 'default'
         RETURNING {SETTINGS_COLS}"
    );
    let updated: LetterSettingsRecord = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(attachment_id)
        .bind(actor_uuid)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok((updated, old_id))
}
