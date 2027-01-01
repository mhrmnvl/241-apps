use service_kit::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::curricula::domain::{
    CurriculumSubjectChange, DEFAULT_PASSING_SCORE, PassingScoreQuery, ResolvedPassingScoreDto,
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

pub(super) async fn create_or_restore_tx(
    tx: &mut Transaction<'_, Postgres>,
    item: ValidatedCreateCurriculumSubject,
    default_passing_score: i32,
) -> Result<Option<Uuid>, AppError> {
    let active: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM curriculum_subjects
         WHERE curriculum_id = $1 AND subject_id = $2 AND deleted_at IS NULL)",
    )
    .bind(item.curriculum_id)
    .bind(item.subject_id)
    .fetch_one(&mut **tx)
    .await?;
    if active {
        return Ok(None);
    }
    let passing_score = item.passing_score.unwrap_or(default_passing_score);
    let restored: Option<Uuid> = sqlx::query_scalar(
        "UPDATE curriculum_subjects
         SET deleted_at = NULL, hours_per_week = $3, passing_score = $4
         WHERE id = (SELECT id FROM curriculum_subjects
             WHERE curriculum_id = $1 AND subject_id = $2
             ORDER BY deleted_at DESC, id ASC LIMIT 1)
           AND deleted_at IS NOT NULL
         RETURNING id",
    )
    .bind(item.curriculum_id)
    .bind(item.subject_id)
    .bind(item.hours_per_week)
    .bind(passing_score)
    .fetch_optional(&mut **tx)
    .await?;
    if restored.is_some() {
        return Ok(restored);
    }
    let created: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO curriculum_subjects (curriculum_id, subject_id, hours_per_week, passing_score)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (curriculum_id, subject_id) WHERE deleted_at IS NULL DO NOTHING
         RETURNING id",
    )
    .bind(item.curriculum_id)
    .bind(item.subject_id)
    .bind(item.hours_per_week)
    .bind(passing_score)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(created)
}

pub(crate) async fn create_many(
    pool: &PgPool,
    items: &[ValidatedCreateCurriculumSubject],
) -> Result<Vec<Option<Uuid>>, AppError> {
    let mut tx = pool.begin().await?;
    let default_passing_score = if items.iter().any(|item| item.passing_score.is_none()) {
        sqlx::query_scalar("SELECT default_passing_score FROM academic_settings WHERE singleton")
            .fetch_optional(&mut *tx)
            .await?
            .unwrap_or(DEFAULT_PASSING_SCORE)
    } else {
        DEFAULT_PASSING_SCORE
    };
    let mut created = Vec::with_capacity(items.len());
    for &item in items {
        created.push(create_or_restore_tx(&mut tx, item, default_passing_score).await?);
    }
    tx.commit().await?;
    Ok(created)
}

pub(crate) async fn update_many(
    pool: &PgPool,
    items: &[CurriculumSubjectChange],
) -> Result<u64, AppError> {
    let ids: Vec<_> = items.iter().map(|item| item.id).collect();
    let mut tx = pool.begin().await?;
    let locked: Vec<Uuid> = sqlx::query_scalar(
        "SELECT cs.id FROM curriculum_subjects cs
         JOIN curricula c ON c.id = cs.curriculum_id AND c.deleted_at IS NULL
         JOIN subjects s ON s.id = cs.subject_id AND s.deleted_at IS NULL
         WHERE cs.id = ANY($1) AND cs.deleted_at IS NULL
         ORDER BY cs.id FOR UPDATE OF cs",
    )
    .bind(&ids)
    .fetch_all(&mut *tx)
    .await?;
    if locked.len() != ids.len() {
        return Err(AppError::not_found("CURRICULUM_SUBJECT_NOT_FOUND"));
    }
    let hours: Vec<_> = items.iter().map(|item| item.hours_per_week).collect();
    let scores: Vec<_> = items.iter().map(|item| item.passing_score).collect();
    let updated = sqlx::query(
        "UPDATE curriculum_subjects cs SET
             hours_per_week = COALESCE(input.hours, cs.hours_per_week),
             passing_score = COALESCE(input.score, cs.passing_score)
         FROM UNNEST($1::uuid[], $2::int[], $3::int[]) AS input(id, hours, score)
         WHERE cs.id = input.id AND (input.hours <> cs.hours_per_week OR input.score <> cs.passing_score)",
    )
    .bind(&ids)
    .bind(&hours)
    .bind(&scores)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    tx.commit().await?;
    Ok(updated)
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
