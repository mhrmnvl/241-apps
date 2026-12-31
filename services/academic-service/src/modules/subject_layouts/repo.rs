use std::collections::HashSet;

use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

pub(crate) async fn load_curriculum_subject_ids(
    pool: &PgPool,
    grade_id: Uuid,
) -> Result<HashSet<Uuid>, AppError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT cs.subject_id
         FROM grade_academic_years gay
         JOIN academic_years ay ON ay.id = gay.academic_year_id
         JOIN curricula c ON c.id = gay.curriculum_id
         JOIN curriculum_subjects cs ON cs.curriculum_id = c.id
         WHERE gay.grade_id = $1
           AND ay.is_active = true AND ay.deleted_at IS NULL
           AND c.is_active = true AND c.deleted_at IS NULL
           AND cs.deleted_at IS NULL",
    )
    .bind(grade_id)
    .fetch_all(pool)
    .await?;
    Ok(ids.into_iter().collect())
}
