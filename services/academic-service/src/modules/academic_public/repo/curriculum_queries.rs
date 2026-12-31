use std::collections::{HashMap, HashSet};

use service_kit::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(FromRow)]
pub(super) struct GradeYearRow {
    pub grade_id: Uuid,
    pub grade_name: String,
    pub grade_level: i32,
    pub curriculum_id: Uuid,
    pub curriculum_name: String,
    pub curriculum_is_active: bool,
    pub curriculum_deleted: bool,
}

pub(super) async fn fetch_grade_year_rows(
    pool: &PgPool,
    year_id: Uuid,
) -> Result<Vec<GradeYearRow>, AppError> {
    let rows = sqlx::query_as(
        "SELECT g.id AS grade_id, g.name AS grade_name, g.level AS grade_level,
                c.id AS curriculum_id, c.name AS curriculum_name,
                c.is_active AS curriculum_is_active,
                (c.deleted_at IS NOT NULL) AS curriculum_deleted
         FROM grade_academic_years gay
         INNER JOIN grades g ON g.id = gay.grade_id
         INNER JOIN curricula c ON c.id = gay.curriculum_id
         WHERE gay.academic_year_id = $1
           AND g.is_active = true
           AND g.deleted_at IS NULL
         ORDER BY g.level ASC",
    )
    .bind(year_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(super) async fn fetch_curriculum_subject_ids(
    pool: &PgPool,
    curriculum_ids: &[Uuid],
) -> Result<HashMap<Uuid, HashSet<Uuid>>, AppError> {
    let rows: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT curriculum_id, subject_id FROM curriculum_subjects
         WHERE curriculum_id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(curriculum_ids)
    .fetch_all(pool)
    .await?;
    let mut by_curriculum: HashMap<Uuid, HashSet<Uuid>> = HashMap::new();
    for (curriculum_id, subject_id) in rows {
        by_curriculum
            .entry(curriculum_id)
            .or_default()
            .insert(subject_id);
    }
    Ok(by_curriculum)
}
