use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::curricula::domain::{
    BulkCreateCurriculumSubjectsResultDto, PassingScoreQuery, ResolvedPassingScoreDto,
    ValidatedCreateCurriculumSubject,
};

#[derive(FromRow)]
struct PassingScoreRow {
    grade_id: Uuid,
    academic_year_id: Uuid,
    subject_id: Uuid,
    passing_score: i32,
}

impl From<PassingScoreRow> for ResolvedPassingScoreDto {
    fn from(row: PassingScoreRow) -> Self {
        Self {
            grade_id: row.grade_id,
            academic_year_id: row.academic_year_id,
            subject_id: row.subject_id,
            passing_score: row.passing_score,
        }
    }
}

pub(crate) async fn count_live_curricula(pool: &PgPool, ids: &[Uuid]) -> Result<i64, AppError> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM curricula WHERE id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(ids)
    .fetch_one(pool)
    .await?;
    Ok(count)
}

pub(crate) async fn count_live_subjects(pool: &PgPool, ids: &[Uuid]) -> Result<i64, AppError> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM subjects WHERE id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(ids)
    .fetch_one(pool)
    .await?;
    Ok(count)
}

async fn apply_bulk_item(
    tx: &mut Transaction<'_, Postgres>,
    item: ValidatedCreateCurriculumSubject,
) -> Result<bool, AppError> {
    let active: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM curriculum_subjects
         WHERE curriculum_id = $1 AND subject_id = $2 AND deleted_at IS NULL LIMIT 1",
    )
    .bind(item.curriculum_id)
    .bind(item.subject_id)
    .fetch_optional(&mut **tx)
    .await?;
    if active.is_some() {
        return Ok(false);
    }
    let soft_deleted: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM curriculum_subjects
         WHERE curriculum_id = $1 AND subject_id = $2 AND deleted_at IS NOT NULL
         ORDER BY deleted_at DESC, id ASC LIMIT 1",
    )
    .bind(item.curriculum_id)
    .bind(item.subject_id)
    .fetch_optional(&mut **tx)
    .await?;
    if let Some(soft_id) = soft_deleted {
        sqlx::query(
            "UPDATE curriculum_subjects
             SET deleted_at = NULL, hours_per_week = $2, passing_score = $3 WHERE id = $1",
        )
        .bind(soft_id)
        .bind(item.hours_per_week)
        .bind(item.passing_score)
        .execute(&mut **tx)
        .await?;
    } else {
        sqlx::query(
            "INSERT INTO curriculum_subjects (curriculum_id, subject_id, hours_per_week, passing_score)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(item.curriculum_id)
        .bind(item.subject_id)
        .bind(item.hours_per_week)
        .bind(item.passing_score)
        .execute(&mut **tx)
        .await?;
    }
    Ok(true)
}

pub(crate) async fn bulk_create_tx(
    pool: &PgPool,
    items: &[ValidatedCreateCurriculumSubject],
) -> Result<BulkCreateCurriculumSubjectsResultDto, AppError> {
    let mut tx = pool.begin().await?;
    let mut created: i64 = 0;
    let mut skipped: i64 = 0;
    for &item in items {
        if apply_bulk_item(&mut tx, item).await? {
            created += 1;
        } else {
            skipped += 1;
        }
    }
    tx.commit().await?;
    Ok(BulkCreateCurriculumSubjectsResultDto { created, skipped })
}

pub(crate) async fn find_passing_scores(
    pool: &PgPool,
    queries: &[PassingScoreQuery],
) -> Result<Vec<ResolvedPassingScoreDto>, AppError> {
    let grade_ids: Vec<Uuid> = queries.iter().map(|q| q.grade_id).collect();
    let academic_year_ids: Vec<Uuid> = queries.iter().map(|q| q.academic_year_id).collect();
    let subject_ids: Vec<Uuid> = queries.iter().map(|q| q.subject_id).collect();
    let rows: Vec<PassingScoreRow> = sqlx::query_as(
        "SELECT q.grade_id, q.academic_year_id, q.subject_id, cs.passing_score
         FROM UNNEST($1::uuid[], $2::uuid[], $3::uuid[]) WITH ORDINALITY
             AS q(grade_id, academic_year_id, subject_id, ord)
         JOIN grade_academic_years gay
             ON gay.grade_id = q.grade_id AND gay.academic_year_id = q.academic_year_id
         JOIN grades g ON g.id = gay.grade_id AND g.deleted_at IS NULL
         JOIN curricula c ON c.id = gay.curriculum_id AND c.deleted_at IS NULL
         JOIN curriculum_subjects cs
             ON cs.curriculum_id = c.id AND cs.subject_id = q.subject_id
            AND cs.deleted_at IS NULL
         JOIN subjects s ON s.id = cs.subject_id AND s.deleted_at IS NULL
         ORDER BY q.ord ASC",
    )
    .bind(&grade_ids)
    .bind(&academic_year_ids)
    .bind(&subject_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(ResolvedPassingScoreDto::from)
        .collect())
}
