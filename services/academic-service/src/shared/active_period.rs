use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn resolve_active_academic_year_id(pool: &PgPool) -> Result<Option<Uuid>, AppError> {
    let id = sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM academic_years WHERE is_active = true AND deleted_at IS NULL LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;
    Ok(id)
}

pub async fn resolve_active_semester_id(pool: &PgPool) -> Result<Option<Uuid>, AppError> {
    let id = sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM semesters WHERE is_active = true AND deleted_at IS NULL LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;
    Ok(id)
}
