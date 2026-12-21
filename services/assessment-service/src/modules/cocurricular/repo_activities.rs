use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::dtos::CocurricularLevelInput;

pub(crate) async fn insert_activity(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Uuid,
    dimension: &str,
    description: &str,
    created_by_user_id: Uuid,
) -> Result<Uuid, AppError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO cocurricular_activities \
             (classroom_id, semester_id, dimension, description, created_by_user_id) \
         VALUES ($1, $2, $3, $4, $5) \
         RETURNING id",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .bind(dimension)
    .bind(description)
    .bind(created_by_user_id)
    .fetch_one(pool)
    .await?;
    Ok(id)
}

pub(crate) async fn update_activity(
    pool: &PgPool,
    id: Uuid,
    dimension: Option<&str>,
    description: Option<&str>,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE cocurricular_activities \
         SET dimension = COALESCE($2, dimension), \
             description = COALESCE($3, description), \
             scores_updated_at = CASE WHEN submitted_at IS NOT NULL THEN NOW() ELSE scores_updated_at END, \
             updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(dimension)
    .bind(description)
    .execute(pool)
    .await?;
    Ok(())
}

pub(crate) async fn soft_delete_activity(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE cocurricular_activities \
         SET deleted_at = NOW(), updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

pub(crate) async fn save_scores_tx(
    pool: &PgPool,
    activity_id: Uuid,
    rows: &[CocurricularLevelInput],
) -> Result<(), AppError> {
    if rows.is_empty() {
        return Ok(());
    }
    let mut tx = pool.begin().await?;
    for row in rows {
        if let Some(level) = row.level {
            sqlx::query(
                "INSERT INTO cocurricular_scores (activity_id, enrollment_id, level, updated_at) \
                 VALUES ($1, $2, $3, NOW()) \
                 ON CONFLICT (activity_id, enrollment_id) DO UPDATE SET \
                     level = EXCLUDED.level, \
                     updated_at = NOW()",
            )
            .bind(activity_id)
            .bind(row.enrollment_id)
            .bind(level.as_str())
            .execute(&mut *tx)
            .await?;
        } else {
            sqlx::query(
                "DELETE FROM cocurricular_scores \
                 WHERE activity_id = $1 AND enrollment_id = $2",
            )
            .bind(activity_id)
            .bind(row.enrollment_id)
            .execute(&mut *tx)
            .await?;
        }
    }
    sqlx::query(
        "UPDATE cocurricular_activities \
         SET scores_updated_at = NOW(), updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(activity_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

pub(crate) async fn submit_activity_tx(
    pool: &PgPool,
    activity_id: Uuid,
    submitted_by_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE cocurricular_activities ca \
         SET submitted_at = NOW(), \
             submitted_by_id = $2, \
             scores_updated_at = NULL, \
             submitted_scores = COALESCE( \
                 (SELECT jsonb_object_agg(cs.enrollment_id::text, cs.level) \
                  FROM cocurricular_scores cs \
                  WHERE cs.activity_id = ca.id), \
                 '{}'::jsonb \
             ), \
             updated_at = NOW() \
         WHERE ca.id = $1 AND ca.deleted_at IS NULL",
    )
    .bind(activity_id)
    .bind(submitted_by_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub(crate) async fn submit_classroom_tx(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Uuid,
    submitted_by_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE cocurricular_activities ca \
         SET submitted_at = NOW(), \
             submitted_by_id = $3, \
             scores_updated_at = NULL, \
             submitted_scores = COALESCE( \
                 (SELECT jsonb_object_agg(cs.enrollment_id::text, cs.level) \
                  FROM cocurricular_scores cs \
                  WHERE cs.activity_id = ca.id), \
                 '{}'::jsonb \
             ), \
             updated_at = NOW() \
         WHERE ca.classroom_id = $1 AND ca.semester_id = $2 AND ca.deleted_at IS NULL",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .bind(submitted_by_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub(crate) async fn replace_teachers_tx(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Uuid,
    employee_ids: &[Uuid],
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        "DELETE FROM cocurricular_teachers \
         WHERE classroom_id = $1 AND semester_id = $2 AND NOT (employee_id = ANY($3))",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .bind(employee_ids)
    .execute(&mut *tx)
    .await?;
    for &employee_id in employee_ids {
        sqlx::query(
            "INSERT INTO cocurricular_teachers (classroom_id, semester_id, employee_id) \
             VALUES ($1, $2, $3) \
             ON CONFLICT (classroom_id, semester_id, employee_id) DO NOTHING",
        )
        .bind(classroom_id)
        .bind(semester_id)
        .bind(employee_id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}
