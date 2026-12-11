use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::letters::domain::LetterStatus;
use crate::modules::letters::repo::attachments::auto_link_incident_evidences_in_tx;
use crate::modules::letters::repo::queries::find_letter_by_id;
use crate::modules::letters::repo::subjects::replace_subjects_in_tx;
use crate::modules::letters::repo::{LetterRecord, NewLetter, NewLetterSubject};

pub(super) async fn lock_letter_for_update(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<LetterStatus, AppError> {
    let raw: Option<String> = sqlx::query_scalar(
        "SELECT status FROM counseling_letters WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    let raw = raw.ok_or_else(|| AppError::not_found("Surat tidak ditemukan"))?;
    LetterStatus::from_db(&raw)
}

const INSERT_LETTER_SQL: &str = "
    INSERT INTO counseling_letters
        (letter_type, warning_level, semester_id, academic_year_label, letter_year,
         letter_date, city, subject, attachment_label, subject_kind,
         student_id, student_user_id, student_nis_snapshot, student_name_snapshot,
         classroom_name_snapshot, birth_place_date_snapshot, parent_name_snapshot,
         recipient_name, recipient_address, details_json, body_text,
         incident_id, case_id, activity_id, primary_signer_id, secondary_signer_id,
         include_student_signature, include_parent_signature,
         use_digital_signature, use_digital_stamp, notes, created_by_user_id)
    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10,
            $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21,
            $22, $23, $24, $25, $26, $27, $28, $29, $30, $31, $32)
    RETURNING id
";

async fn insert_letter_row(
    tx: &mut Transaction<'_, Postgres>,
    row: &NewLetter<'_>,
) -> Result<Uuid, AppError> {
    Ok(sqlx::query_scalar(INSERT_LETTER_SQL)
        .bind(row.letter_type.as_db())
        .bind(row.warning_level)
        .bind(row.semester_id)
        .bind(row.academic_year_label)
        .bind(row.letter_year)
        .bind(jiff_sqlx::Date::from(row.letter_date))
        .bind(row.city)
        .bind(row.subject)
        .bind(row.attachment_label)
        .bind(row.subject_kind.as_db())
        .bind(row.student_id)
        .bind(row.student_user_id)
        .bind(row.student_nis_snapshot)
        .bind(row.student_name_snapshot)
        .bind(row.classroom_name_snapshot)
        .bind(row.birth_place_date_snapshot)
        .bind(row.parent_name_snapshot)
        .bind(row.recipient_name)
        .bind(row.recipient_address)
        .bind(&row.details_json)
        .bind(row.body_text)
        .bind(row.incident_id)
        .bind(row.case_id)
        .bind(row.activity_id)
        .bind(row.primary_signer_id)
        .bind(row.secondary_signer_id)
        .bind(row.include_student_signature)
        .bind(row.include_parent_signature)
        .bind(row.use_digital_signature)
        .bind(row.use_digital_stamp)
        .bind(row.notes)
        .bind(row.created_by_user_id)
        .fetch_one(&mut **tx)
        .await?)
}

pub(in crate::modules::letters) async fn insert_letter(
    pool: &PgPool,
    row: &NewLetter<'_>,
    subjects: &[NewLetterSubject],
) -> Result<LetterRecord, AppError> {
    let mut tx = pool.begin().await?;
    let id = insert_letter_row(&mut tx, row).await?;
    if !subjects.is_empty() {
        replace_subjects_in_tx(&mut tx, id, subjects).await?;
    }
    if let Some(inc_id) = row.incident_id {
        let count = auto_link_incident_evidences_in_tx(&mut tx, id, inc_id).await?;
        if count > 0 && row.attachment_label == "-" {
            sqlx::query("UPDATE counseling_letters SET attachment_label = $2 WHERE id = $1")
                .bind(id)
                .bind(format!("{count} berkas bukti"))
                .execute(&mut *tx)
                .await?;
        }
    }
    tx.commit().await?;
    find_letter_by_id(pool, id).await
}
