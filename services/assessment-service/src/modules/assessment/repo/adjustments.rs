use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::assessment::score_writer::{ScoreRow, ScoreSource, write_scores_tx};
use crate::shared::classroom_lock::{ClassScope, ensure_class_unlocked_tx};
use crate::shared::exam_sync::{ExamPeriod, exam_item_for};
use crate::shared::types::AssessmentType;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct ExamScoreCandidateRow {
    pub enrollment_id: Uuid,
    pub student_name: Option<String>,
    pub exam_type: Option<String>,
    pub score: f64,
}

pub(crate) async fn list_exam_titles(
    pool: &PgPool,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<String>, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT DISTINCT exam_title FROM exam_scores \
         WHERE classroom_id = $1 AND subject_id = $2 AND semester_id = $3 \
         ORDER BY exam_title ASC",
    )
    .bind(classroom_id)
    .bind(subject_id)
    .bind(semester_id)
    .fetch_all(pool)
    .await?)
}

pub(crate) async fn find_exam_scores_for_scope(
    pool: &PgPool,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
    exam_title: &str,
) -> Result<Vec<ExamScoreCandidateRow>, AppError> {
    Ok(sqlx::query_as::<_, ExamScoreCandidateRow>(
        "SELECT enrollment_id, student_name, exam_type, score \
         FROM exam_scores \
         WHERE classroom_id = $1 AND subject_id = $2 AND semester_id = $3 AND exam_title = $4 \
         ORDER BY student_name ASC, id ASC",
    )
    .bind(classroom_id)
    .bind(subject_id)
    .bind(semester_id)
    .bind(exam_title)
    .fetch_all(pool)
    .await?)
}

async fn find_or_create_item_tx(
    tx: &mut Transaction<'_, Postgres>,
    teaching_assignment_id: Uuid,
    name: &str,
    item_type: AssessmentType,
) -> Result<Uuid, AppError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1)::bigint)")
        .bind(teaching_assignment_id.to_string())
        .execute(&mut **tx)
        .await?;
    let existing: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM assessment_items \
         WHERE teaching_assignment_id = $1 \
           AND deleted_at IS NULL \
           AND LOWER(TRIM(name)) = LOWER(TRIM($2)) \
           AND type = $3 \
         ORDER BY id ASC LIMIT 1",
    )
    .bind(teaching_assignment_id)
    .bind(name)
    .bind(item_type.as_str())
    .fetch_optional(&mut **tx)
    .await?;
    if let Some(id) = existing {
        return Ok(id);
    }
    Ok(sqlx::query_scalar(
        "INSERT INTO assessment_items (teaching_assignment_id, name, type, weight, max_score) \
         VALUES ($1, $2, $3, 1, 100) RETURNING id",
    )
    .bind(teaching_assignment_id)
    .bind(name)
    .bind(item_type.as_str())
    .fetch_one(&mut **tx)
    .await?)
}

pub(crate) async fn apply_exam_import_tx(
    pool: &PgPool,
    class: &ClassScope,
    teaching_assignment_id: Uuid,
    item_name: &str,
    item_type: AssessmentType,
    existing_item_id: Option<Uuid>,
    rows: &[ScoreRow],
) -> Result<Uuid, AppError> {
    let mut tx = pool.begin().await?;
    ensure_class_unlocked_tx(&mut tx, class).await?;
    let item_id = match existing_item_id {
        Some(id) => id,
        None => {
            find_or_create_item_tx(&mut tx, teaching_assignment_id, item_name, item_type).await?
        }
    };
    write_scores_tx(&mut tx, class, item_id, ScoreSource::ExamImport, None, rows).await?;
    tx.commit().await?;
    Ok(item_id)
}

pub(crate) async fn save_exam_adjustments_tx(
    pool: &PgPool,
    class: &ClassScope,
    teaching_assignment_id: Uuid,
    period: &ExamPeriod,
    adjusted_by_id: Uuid,
    rows: &[ScoreRow],
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    ensure_class_unlocked_tx(&mut tx, class).await?;
    let item_id = exam_item_for(&mut tx, teaching_assignment_id, period).await?;
    write_scores_tx(
        &mut tx,
        class,
        item_id,
        ScoreSource::Teacher,
        Some(adjusted_by_id),
        rows,
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
