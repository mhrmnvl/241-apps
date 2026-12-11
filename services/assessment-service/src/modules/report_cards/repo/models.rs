use std::collections::HashMap;

use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::report_cards::dtos::ReportCardSubjectDto;
use crate::shared::types::PredicateLetter;

#[derive(Debug, Clone)]
pub(crate) struct ReportCardRow {
    pub id: Uuid,
    pub enrollment_id: Uuid,
    pub total_average: Option<f64>,
    pub rank: Option<i32>,
    pub employee_note: Option<String>,
    pub is_published: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub subjects: Vec<ReportCardSubjectDto>,
}

#[derive(sqlx::FromRow)]
pub(super) struct CardDbRow {
    pub id: Uuid,
    pub enrollment_id: Uuid,
    pub total_average: Option<f64>,
    pub rank: Option<i32>,
    pub employee_note: Option<String>,
    pub is_published: bool,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

#[derive(sqlx::FromRow)]
struct SubjectDbRow {
    id: Uuid,
    report_card_id: Uuid,
    subject_id: Uuid,
    subject_code: Option<String>,
    subject_name: String,
    score: f64,
    passing_score: i32,
    predicate: String,
    description: String,
    is_complete: bool,
}

async fn load_subjects_for_cards(
    pool: &PgPool,
    card_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<ReportCardSubjectDto>>, AppError> {
    if card_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, SubjectDbRow>(
        "SELECT id, report_card_id, subject_id, subject_code, subject_name, \
         score, passing_score, predicate, description, is_complete \
         FROM report_card_subjects \
         WHERE report_card_id = ANY($1) \
         ORDER BY subject_name ASC, id ASC",
    )
    .bind(card_ids)
    .fetch_all(pool)
    .await?;
    let mut out: HashMap<Uuid, Vec<ReportCardSubjectDto>> = HashMap::with_capacity(card_ids.len());
    for row in rows {
        out.entry(row.report_card_id)
            .or_default()
            .push(ReportCardSubjectDto {
                id: row.id,
                report_card_id: row.report_card_id,
                subject_id: row.subject_id,
                subject_code: row.subject_code,
                subject_name: row.subject_name,
                score: row.score,
                passing_score: row.passing_score,
                predicate: PredicateLetter::from_db(&row.predicate)?,
                description: row.description,
                is_complete: row.is_complete,
            });
    }
    Ok(out)
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ReportCardStateRow {
    pub id: Uuid,
    pub total_average: Option<f64>,
    pub is_published: bool,
}

#[derive(sqlx::FromRow)]
struct CardStateDbRow {
    id: Uuid,
    enrollment_id: Uuid,
    total_average: Option<f64>,
    is_published: bool,
}

pub(crate) async fn find_states_by_enrollment_ids(
    pool: &PgPool,
    enrollment_ids: &[Uuid],
) -> Result<HashMap<Uuid, ReportCardStateRow>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, CardStateDbRow>(
        "SELECT id, enrollment_id, total_average, is_published \
         FROM report_cards \
         WHERE enrollment_id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(enrollment_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            (
                row.enrollment_id,
                ReportCardStateRow {
                    id: row.id,
                    total_average: row.total_average,
                    is_published: row.is_published,
                },
            )
        })
        .collect())
}

pub(super) async fn attach_subjects(
    pool: &PgPool,
    rows: Vec<CardDbRow>,
) -> Result<Vec<ReportCardRow>, AppError> {
    let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let mut subjects_map = load_subjects_for_cards(pool, &ids).await?;
    Ok(rows
        .into_iter()
        .map(|row| ReportCardRow {
            subjects: subjects_map.remove(&row.id).unwrap_or_default(),
            id: row.id,
            enrollment_id: row.enrollment_id,
            total_average: row.total_average,
            rank: row.rank,
            employee_note: row.employee_note,
            is_published: row.is_published,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
        .collect())
}
