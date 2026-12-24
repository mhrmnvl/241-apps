use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::attachments::lock_active_attachment_in_tx;
use crate::modules::letters::domain::{
    LetterNumberParams, LetterStatus, LetterType, format_letter_number,
};
use crate::modules::letters::repo::LetterRecord;
use crate::modules::letters::repo::LetterSettingsRecord;
use crate::modules::letters::repo::issue_signers::resolve_signers_snapshot_in_tx;
use crate::modules::letters::repo::queries::find_letter_by_id;
use crate::modules::letters::use_cases::signer_people::SignerPeople;
use crate::platform::profile_lookup::SchoolProfileRef;

#[derive(FromRow)]
struct LockedLetterIssueRow {
    letter_type: String,
    status: String,
    letter_year: i32,
    letter_date: jiff_sqlx::Date,
    primary_signer_id: Option<Uuid>,
    secondary_signer_id: Option<Uuid>,
}

async fn load_and_lock_settings(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<LetterSettingsRecord, AppError> {
    let settings: Option<LetterSettingsRecord> = sqlx::query_as(
        "SELECT id, institution_code, academic_year_code, number_pattern, default_city,
                arabic_institution_name, institution_title,
                accreditation_bar, closing_motto_arabic, logo_attachment_id, stamp_attachment_id,
                updated_by_user_id, updated_at
         FROM counseling_letter_settings
         WHERE key = 'default'
         FOR SHARE",
    )
    .fetch_optional(&mut **tx)
    .await?;
    let settings = settings.ok_or_else(|| AppError::not_found("LETTER_SETTINGS_NOT_FOUND"))?;
    if let Some(logo_id) = settings.logo_attachment_id {
        lock_active_attachment_in_tx(tx, logo_id).await?;
    }
    if let Some(stamp_id) = settings.stamp_attachment_id {
        lock_active_attachment_in_tx(tx, stamp_id).await?;
    }
    Ok(settings)
}

async fn lock_letter_attachments_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    letter_id: Uuid,
) -> Result<(), AppError> {
    let attachment_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT attachment_id FROM counseling_letter_attachments WHERE letter_id = $1",
    )
    .bind(letter_id)
    .fetch_all(&mut **tx)
    .await?;
    for aid in attachment_ids {
        lock_active_attachment_in_tx(tx, aid).await?;
    }
    Ok(())
}

async fn allocate_sequence_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    letter_type: LetterType,
    letter_year: i32,
) -> Result<i32, AppError> {
    Ok(sqlx::query_scalar(
        "INSERT INTO counseling_sequence_counters (scope, year, last_number)
         VALUES ($1, $2, 1)
         ON CONFLICT (scope, year) DO UPDATE
         SET last_number = counseling_sequence_counters.last_number + 1
         RETURNING last_number",
    )
    .bind(letter_type.counter_scope())
    .bind(letter_year)
    .fetch_one(&mut **tx)
    .await?)
}

struct IssuedLetterMutation {
    seq: i32,
    number: String,
    primary_id: Option<Uuid>,
    secondary_id: Option<Uuid>,
    lh_json: serde_json::Value,
    sg_json: serde_json::Value,
}

async fn apply_issued_update(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    actor_uuid: Uuid,
    m: IssuedLetterMutation,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE counseling_letters
         SET status = 'ISSUED', sequence_number = $2, letter_number = $3,
             primary_signer_id = $4, secondary_signer_id = $5,
             letterhead_snapshot = $6, signers_snapshot = $7,
             issued_at = now(), issued_by_user_id = $8,
             updated_by_user_id = $8, updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(m.seq)
    .bind(&m.number)
    .bind(m.primary_id)
    .bind(m.secondary_id)
    .bind(m.lh_json)
    .bind(m.sg_json)
    .bind(actor_uuid)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn prepare_issued_mutation(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    row: &LockedLetterIssueRow,
    school: &SchoolProfileRef,
    people: &SignerPeople,
) -> Result<IssuedLetterMutation, AppError> {
    let letter_type = LetterType::from_db(&row.letter_type)?;
    let settings = load_and_lock_settings(tx).await?;
    lock_letter_attachments_in_tx(tx, id).await?;
    let (primary_id, secondary_id, signers) = resolve_signers_snapshot_in_tx(
        tx,
        letter_type,
        row.primary_signer_id,
        row.secondary_signer_id,
        people,
    )
    .await?;
    let seq = allocate_sequence_in_tx(tx, letter_type, row.letter_year).await?;
    let number = format_letter_number(&LetterNumberParams {
        pattern: &settings.number_pattern,
        sequence_number: seq,
        institution_code: &settings.institution_code,
        academic_year_code: &settings.academic_year_code,
        letter_type,
        letter_date: row.letter_date.to_jiff(),
    })?;
    let lh_json = serde_json::to_value(settings.letterhead(school))
        .map_err(|e| AppError::internal(format!("failed to serialize letterhead_snapshot: {e}")))?;
    let sg_json = serde_json::to_value(&signers)
        .map_err(|e| AppError::internal(format!("failed to serialize signers_snapshot: {e}")))?;
    Ok(IssuedLetterMutation {
        seq,
        number,
        primary_id,
        secondary_id,
        lh_json,
        sg_json,
    })
}

pub(in crate::modules::letters) async fn issue_letter(
    pool: &PgPool,
    id: Uuid,
    actor_uuid: Uuid,
    school: &SchoolProfileRef,
    people: &SignerPeople,
) -> Result<LetterRecord, AppError> {
    let mut tx = pool.begin().await?;
    let row: Option<LockedLetterIssueRow> = sqlx::query_as(
        "SELECT letter_type, status, letter_year, letter_date, primary_signer_id, secondary_signer_id
         FROM counseling_letters WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("LETTER_NOT_FOUND"))?;
    if !LetterStatus::from_db(&row.status)?.can_edit_draft() {
        return Err(AppError::conflict("LETTER_NOT_DRAFT"));
    }
    let mutation = prepare_issued_mutation(&mut tx, id, &row, school, people).await?;
    apply_issued_update(&mut tx, id, actor_uuid, mutation).await?;
    tx.commit().await?;
    find_letter_by_id(pool, id).await
}
