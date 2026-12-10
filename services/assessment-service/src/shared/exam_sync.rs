use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::platform::academic_lookup::AcademicLookupPort;
use crate::shared::types::AssessmentType;

const ITEM_NAME_MAX_LENGTH: usize = 100;
const MAKEUP_SUFFIX: &str = "(Susulan)";

#[derive(Debug, Clone, PartialEq)]
pub struct ExamSyncInput {
    pub enrollment_id: Uuid,
    pub classroom_id: Uuid,
    pub subject_id: Uuid,
    pub semester_id: Uuid,
    pub exam_title: String,
    pub event_name: Option<String>,
    pub exam_type: Option<String>,
    pub score: f64,
}

fn without_makeup_suffix(title: &str) -> &str {
    let trimmed = title.trim();
    trimmed.strip_suffix(MAKEUP_SUFFIX).unwrap_or(trimmed)
}

pub fn rapor_item_name_of(event_name: Option<&str>, exam_title: &str) -> String {
    let raw = event_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| without_makeup_suffix(exam_title));
    raw.trim().chars().take(ITEM_NAME_MAX_LENGTH).collect()
}

pub fn rapor_item_type_of(exam_type: Option<&str>) -> AssessmentType {
    if exam_type == Some("MIDTERM") {
        AssessmentType::Midterm
    } else {
        AssessmentType::Final
    }
}

async fn find_or_create_exam_item(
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
         ORDER BY id ASC \
         LIMIT 1",
    )
    .bind(teaching_assignment_id)
    .bind(name)
    .bind(item_type.as_str())
    .fetch_optional(&mut **tx)
    .await?;
    if let Some(id) = existing {
        return Ok(id);
    }
    let created: Uuid = sqlx::query_scalar(
        "INSERT INTO assessment_items (teaching_assignment_id, name, type, weight, max_score) \
         VALUES ($1, $2, $3, 1, 100) \
         RETURNING id",
    )
    .bind(teaching_assignment_id)
    .bind(name)
    .bind(item_type.as_str())
    .fetch_one(&mut **tx)
    .await?;
    Ok(created)
}

async fn upsert_exam_student_score(
    tx: &mut Transaction<'_, Postgres>,
    enrollment_id: Uuid,
    item_id: Uuid,
    score: f64,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO student_scores (enrollment_id, assessment_item_id, score, updated_at) \
         VALUES ($1, $2, $3, NOW()) \
         ON CONFLICT (enrollment_id, assessment_item_id) \
         DO UPDATE SET \
             score = EXCLUDED.score, \
             deleted_at = NULL, \
             corrected_by_id = NULL, \
             corrected_at = NULL, \
             updated_at = NOW()",
    )
    .bind(enrollment_id)
    .bind(item_id)
    .bind(score)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn sync_exam_score_to_assessment(
    pool: &PgPool,
    academic: &dyn AcademicLookupPort,
    input: &ExamSyncInput,
) -> Result<bool, AppError> {
    let Some(teaching_assignment_id) = academic
        .find_teaching_assignment_id(input.classroom_id, input.subject_id, input.semester_id)
        .await?
    else {
        tracing::warn!(
            classroom_id = %input.classroom_id,
            subject_id = %input.subject_id,
            semester_id = %input.semester_id,
            "no teaching assignment for exam score; keeping out of rapor"
        );
        return Ok(false);
    };
    let name = rapor_item_name_of(input.event_name.as_deref(), &input.exam_title);
    let item_type = rapor_item_type_of(input.exam_type.as_deref());
    let mut tx = pool.begin().await?;
    let item_id =
        find_or_create_exam_item(&mut tx, teaching_assignment_id, &name, item_type).await?;
    upsert_exam_student_score(&mut tx, input.enrollment_id, item_id, input.score).await?;
    tx.commit().await?;
    Ok(true)
}
