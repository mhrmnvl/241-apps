use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::PgPool;
use uuid::Uuid;

use super::queries::{ReportCardRow, find_by_id};
use crate::modules::report_cards::domain::DraftCardUpdate;
use crate::shared::grading::SubjectGradeRow;

pub(crate) struct UpsertReportCardInput<'a> {
    pub enrollment_id: Uuid,
    pub total_average: Option<f64>,
    pub employee_note: &'a PatchField<String>,
    pub subjects: &'a [SubjectGradeRow],
}

async fn replace_subjects_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    card_id: Uuid,
    subjects: &[SubjectGradeRow],
) -> Result<(), AppError> {
    sqlx::query("DELETE FROM report_card_subjects WHERE report_card_id = $1")
        .bind(card_id)
        .execute(&mut **tx)
        .await?;
    for row in subjects {
        let code = (!row.code.is_empty()).then_some(row.code.as_str());
        sqlx::query(
            "INSERT INTO report_card_subjects \
             (report_card_id, subject_id, subject_code, subject_name, score, \
              passing_score, predicate, description, is_complete) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(card_id)
        .bind(row.subject_id)
        .bind(code)
        .bind(&row.name)
        .bind(row.score_value)
        .bind(row.passing_score)
        .bind(row.predicate.as_str())
        .bind(&row.description)
        .bind(row.is_complete)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

pub(crate) async fn upsert_draft_tx(
    pool: &PgPool,
    input: UpsertReportCardInput<'_>,
) -> Result<Uuid, AppError> {
    let mut tx = pool.begin().await?;
    let note_changed = input.employee_note.is_changed();
    let note_value = input.employee_note.value().map(String::as_str);
    let card_id = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO report_cards \
         (enrollment_id, total_average, rank, employee_note, is_published, rapor_snapshot, deleted_at, updated_at) \
         VALUES ($1, $2, NULL, $3, FALSE, NULL, NULL, now()) \
         ON CONFLICT (enrollment_id) DO UPDATE SET \
          total_average = EXCLUDED.total_average, \
          rank = NULL, \
          employee_note = CASE \
            WHEN $4 THEN EXCLUDED.employee_note \
            WHEN report_cards.deleted_at IS NOT NULL THEN NULL \
            ELSE report_cards.employee_note \
          END, \
          is_published = FALSE, \
          rapor_snapshot = NULL, \
          deleted_at = NULL, \
          updated_at = now() \
         RETURNING id",
    )
    .bind(input.enrollment_id)
    .bind(input.total_average)
    .bind(note_value)
    .bind(note_changed)
    .fetch_one(&mut *tx)
    .await?;

    replace_subjects_tx(&mut tx, card_id, input.subjects).await?;
    tx.commit().await?;
    Ok(card_id)
}

pub(crate) async fn upsert_with_subjects_tx(
    pool: &PgPool,
    input: UpsertReportCardInput<'_>,
) -> Result<ReportCardRow, AppError> {
    let card_id = upsert_draft_tx(pool, input).await?;
    find_by_id(pool, card_id)
        .await?
        .ok_or_else(|| AppError::internal("failed to reload upserted report card"))
}

pub(crate) async fn apply_draft_averages_and_ranks_tx(
    pool: &PgPool,
    updates: &[DraftCardUpdate],
) -> Result<(), AppError> {
    if updates.is_empty() {
        return Ok(());
    }
    let mut tx = pool.begin().await?;
    for update in updates {
        sqlx::query(
            "UPDATE report_cards \
             SET total_average = $1, rank = $2, updated_at = now() \
             WHERE id = $3 AND is_published = FALSE AND deleted_at IS NULL",
        )
        .bind(update.total_average)
        .bind(update.rank)
        .bind(update.id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

pub(crate) async fn update_employee_note(
    pool: &PgPool,
    id: Uuid,
    note: Option<&str>,
) -> Result<Option<ReportCardRow>, AppError> {
    let updated = sqlx::query(
        "UPDATE report_cards \
         SET employee_note = $1, updated_at = now() \
         WHERE id = $2 AND deleted_at IS NULL",
    )
    .bind(note)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if updated == 0 {
        return Ok(None);
    }
    find_by_id(pool, id).await
}
