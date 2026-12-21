use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::shared::types::CocurricularLevel;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct ActivityRow {
    pub id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub dimension: String,
    pub description: String,
    pub created_by_user_id: Uuid,
    pub submitted_at: Option<jiff_sqlx::Timestamp>,
    pub scores_updated_at: Option<jiff_sqlx::Timestamp>,
}

pub(crate) struct ScoreRow {
    pub activity_id: Uuid,
    pub enrollment_id: Uuid,
    pub level: CocurricularLevel,
}

#[derive(sqlx::FromRow)]
struct ActivityCountRow {
    classroom_id: Uuid,
    activity_count: i64,
}

#[derive(sqlx::FromRow)]
struct RawScoreRow {
    activity_id: Uuid,
    enrollment_id: Uuid,
    level: String,
}

pub(crate) async fn list_assigned_classroom_ids(
    pool: &PgPool,
    employee_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT classroom_id FROM cocurricular_teachers \
         WHERE employee_id = $1 AND semester_id = $2",
    )
    .bind(employee_id)
    .bind(semester_id)
    .fetch_all(pool)
    .await?;
    Ok(ids)
}

pub(crate) async fn is_teacher_assigned(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Uuid,
    employee_id: Uuid,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS( \
             SELECT 1 FROM cocurricular_teachers \
             WHERE classroom_id = $1 AND semester_id = $2 AND employee_id = $3 \
         )",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .bind(employee_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn count_active_activities(
    pool: &PgPool,
    semester_id: Uuid,
    classroom_ids: &[Uuid],
) -> Result<HashMap<Uuid, i64>, AppError> {
    if classroom_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<ActivityCountRow> = sqlx::query_as(
        "SELECT classroom_id, COUNT(*)::BIGINT AS activity_count \
         FROM cocurricular_activities \
         WHERE semester_id = $1 AND classroom_id = ANY($2) AND deleted_at IS NULL \
         GROUP BY classroom_id",
    )
    .bind(semester_id)
    .bind(classroom_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.classroom_id, row.activity_count))
        .collect())
}

pub(crate) async fn list_active_activities(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<ActivityRow>, AppError> {
    let rows: Vec<ActivityRow> = sqlx::query_as(
        "SELECT id, classroom_id, semester_id, dimension, description, created_by_user_id, \
                submitted_at, scores_updated_at \
         FROM cocurricular_activities \
         WHERE classroom_id = $1 AND semester_id = $2 AND deleted_at IS NULL \
         ORDER BY created_at ASC, id ASC",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(crate) async fn find_active_activity(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ActivityRow>, AppError> {
    let row: Option<ActivityRow> = sqlx::query_as(
        "SELECT id, classroom_id, semester_id, dimension, description, created_by_user_id, \
                submitted_at, scores_updated_at \
         FROM cocurricular_activities \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub(crate) async fn list_scores_by_activities(
    pool: &PgPool,
    activity_ids: &[Uuid],
) -> Result<Vec<ScoreRow>, AppError> {
    if activity_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<RawScoreRow> = sqlx::query_as(
        "SELECT activity_id, enrollment_id, level \
         FROM cocurricular_scores \
         WHERE activity_id = ANY($1)",
    )
    .bind(activity_ids)
    .fetch_all(pool)
    .await?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(ScoreRow {
            activity_id: row.activity_id,
            enrollment_id: row.enrollment_id,
            level: CocurricularLevel::from_db(&row.level)?,
        });
    }
    Ok(out)
}

pub(crate) async fn list_teachers(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT employee_id FROM cocurricular_teachers \
         WHERE classroom_id = $1 AND semester_id = $2 \
         ORDER BY created_at ASC, id ASC",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .fetch_all(pool)
    .await?;
    Ok(ids)
}
