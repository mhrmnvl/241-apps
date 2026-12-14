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
    pub event_id: Option<Uuid>,
    pub event_name: Option<String>,
    pub exam_type: Option<String>,
    pub score: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamPeriod {
    pub event_id: Option<Uuid>,
    pub event_name: Option<String>,
    pub exam_title: String,
    pub exam_type: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamItemCandidate {
    pub id: Uuid,
    pub name: String,
    pub assessment_type: AssessmentType,
    pub is_final_override: bool,
    pub exam_event_id: Option<Uuid>,
}

#[derive(sqlx::FromRow)]
struct CandidateDbRow {
    id: Uuid,
    name: String,
    #[sqlx(rename = "type")]
    assessment_type: String,
    is_final_override: bool,
    exam_event_id: Option<Uuid>,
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

pub fn find_exam_item<'a>(
    items: &'a [ExamItemCandidate],
    period: &ExamPeriod,
) -> Option<&'a ExamItemCandidate> {
    let expected_type = rapor_item_type_of(period.exam_type.as_deref());
    let candidates: Vec<&ExamItemCandidate> = items
        .iter()
        .filter(|item| item.assessment_type == expected_type && !item.is_final_override)
        .collect();
    if let Some(event_id) = period.event_id
        && let Some(&linked) = candidates
            .iter()
            .find(|item| item.exam_event_id == Some(event_id))
    {
        return Some(linked);
    }
    let needle =
        rapor_item_name_of(period.event_name.as_deref(), &period.exam_title).to_lowercase();
    candidates
        .into_iter()
        .find(|item| item.exam_event_id.is_none() && item.name.trim().to_lowercase() == needle)
}

async fn load_exam_candidates_tx(
    tx: &mut Transaction<'_, Postgres>,
    teaching_assignment_id: Uuid,
) -> Result<Vec<ExamItemCandidate>, AppError> {
    let rows = sqlx::query_as::<_, CandidateDbRow>(
        "SELECT id, name, type, is_final_override, exam_event_id \
         FROM assessment_items \
         WHERE teaching_assignment_id = $1 AND deleted_at IS NULL \
         ORDER BY id ASC",
    )
    .bind(teaching_assignment_id)
    .fetch_all(&mut **tx)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(ExamItemCandidate {
                id: row.id,
                name: row.name,
                assessment_type: AssessmentType::from_db(&row.assessment_type)?,
                is_final_override: row.is_final_override,
                exam_event_id: row.exam_event_id,
            })
        })
        .collect()
}

pub async fn exam_item_for(
    tx: &mut Transaction<'_, Postgres>,
    teaching_assignment_id: Uuid,
    period: &ExamPeriod,
) -> Result<Uuid, AppError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1)::bigint)")
        .bind(teaching_assignment_id.to_string())
        .execute(&mut **tx)
        .await?;
    let candidates = load_exam_candidates_tx(tx, teaching_assignment_id).await?;
    if let Some(existing) = find_exam_item(&candidates, period) {
        if let Some(event_id) = period.event_id
            && existing.exam_event_id.is_none()
        {
            sqlx::query(
                "UPDATE assessment_items SET exam_event_id = $2, updated_at = NOW() WHERE id = $1",
            )
            .bind(existing.id)
            .bind(event_id)
            .execute(&mut **tx)
            .await?;
        }
        return Ok(existing.id);
    }
    let name = rapor_item_name_of(period.event_name.as_deref(), &period.exam_title);
    let item_type = rapor_item_type_of(period.exam_type.as_deref());
    let created: Uuid = sqlx::query_scalar(
        "INSERT INTO assessment_items \
         (teaching_assignment_id, name, type, weight, max_score, exam_event_id) \
         VALUES ($1, $2, $3, 1, 100, $4) RETURNING id",
    )
    .bind(teaching_assignment_id)
    .bind(&name)
    .bind(item_type.as_str())
    .bind(period.event_id)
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
    let period = ExamPeriod {
        event_id: input.event_id,
        event_name: input.event_name.clone(),
        exam_title: input.exam_title.clone(),
        exam_type: input.exam_type.clone(),
    };
    let mut tx = pool.begin().await?;
    let item_id = exam_item_for(&mut tx, teaching_assignment_id, &period).await?;
    upsert_exam_student_score(&mut tx, input.enrollment_id, item_id, input.score).await?;
    tx.commit().await?;
    Ok(true)
}
