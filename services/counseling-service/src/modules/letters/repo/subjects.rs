use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::letters::repo::{LetterSubjectRecord, NewLetterSubject};

pub(in crate::modules::letters) async fn list_subjects_for_letter(
    pool: &PgPool,
    letter_id: Uuid,
) -> Result<Vec<LetterSubjectRecord>, AppError> {
    Ok(sqlx::query_as(
        "SELECT id, student_id, student_user_id, student_nis_snapshot,
                name_snapshot, class_or_role_snapshot, institution_snapshot, sort_order
         FROM counseling_letter_subjects
         WHERE letter_id = $1
         ORDER BY sort_order ASC, id ASC",
    )
    .bind(letter_id)
    .fetch_all(pool)
    .await?)
}

pub(in crate::modules::letters) async fn replace_subjects_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    letter_id: Uuid,
    subjects: &[NewLetterSubject],
) -> Result<(), AppError> {
    sqlx::query("DELETE FROM counseling_letter_subjects WHERE letter_id = $1")
        .bind(letter_id)
        .execute(&mut **tx)
        .await?;
    for subj in subjects {
        sqlx::query(
            "INSERT INTO counseling_letter_subjects
                (letter_id, student_id, student_user_id, student_nis_snapshot,
                 name_snapshot, class_or_role_snapshot, institution_snapshot, sort_order)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(letter_id)
        .bind(subj.student_id)
        .bind(subj.student_user_id)
        .bind(&subj.student_nis_snapshot)
        .bind(&subj.name_snapshot)
        .bind(&subj.class_or_role_snapshot)
        .bind(&subj.institution_snapshot)
        .bind(subj.sort_order)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

pub(in crate::modules::letters) async fn list_subject_student_ids_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    letter_id: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT student_id
         FROM counseling_letter_subjects
         WHERE letter_id = $1 AND student_id IS NOT NULL",
    )
    .bind(letter_id)
    .fetch_all(&mut **tx)
    .await?)
}
