use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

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
    teaching_assignment_id: Uuid,
    item_name: &str,
    item_type: AssessmentType,
    existing_item_id: Option<Uuid>,
    rows: &[(Uuid, f64)],
) -> Result<Uuid, AppError> {
    let mut tx = pool.begin().await?;
    let item_id = match existing_item_id {
        Some(id) => id,
        None => {
            find_or_create_item_tx(&mut tx, teaching_assignment_id, item_name, item_type).await?
        }
    };
    for &(enrollment_id, score) in rows {
        sqlx::query(
            "INSERT INTO student_scores \
             (enrollment_id, assessment_item_id, score, corrected_by_id, corrected_at, updated_at) \
             VALUES ($1, $2, $3, NULL, NULL, NOW()) \
             ON CONFLICT (enrollment_id, assessment_item_id) DO UPDATE SET \
                 score = EXCLUDED.score, \
                 corrected_by_id = NULL, \
                 corrected_at = NULL, \
                 deleted_at = NULL, \
                 updated_at = NOW()",
        )
        .bind(enrollment_id)
        .bind(item_id)
        .bind(score)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(item_id)
}

pub(crate) async fn save_exam_adjustments_tx(
    pool: &PgPool,
    teaching_assignment_id: Uuid,
    period: &ExamPeriod,
    adjusted_by_id: Uuid,
    rows: &[(Uuid, Option<f64>)],
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let item_id = exam_item_for(&mut tx, teaching_assignment_id, period).await?;
    for &(enrollment_id, adjusted_score) in rows {
        let has_score = adjusted_score.is_some();
        sqlx::query(
            "INSERT INTO student_scores \
             (enrollment_id, assessment_item_id, score, adjusted_score, adjusted_by_id, adjusted_at, updated_at) \
             VALUES ($1, $2, NULL, $3, \
                 CASE WHEN $4 THEN $5 ELSE NULL END, \
                 CASE WHEN $4 THEN NOW() ELSE NULL END, NOW()) \
             ON CONFLICT (enrollment_id, assessment_item_id) DO UPDATE SET \
                 adjusted_score = EXCLUDED.adjusted_score, \
                 adjusted_by_id = EXCLUDED.adjusted_by_id, \
                 adjusted_at = EXCLUDED.adjusted_at, \
                 deleted_at = NULL, \
                 updated_at = NOW()",
        )
        .bind(enrollment_id)
        .bind(item_id)
        .bind(adjusted_score)
        .bind(has_score)
        .bind(adjusted_by_id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}
