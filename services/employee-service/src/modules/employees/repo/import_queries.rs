use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(FromRow)]
pub(in crate::modules::employees) struct ActiveEmploymentTypeCode {
    pub id: Uuid,
    pub code: String,
}

pub(in crate::modules::employees) async fn list_active_employment_types(
    pool: &PgPool,
) -> Result<Vec<ActiveEmploymentTypeCode>, AppError> {
    Ok(sqlx::query_as(
        "SELECT id, code
         FROM employment_types
         WHERE deleted_at IS NULL
         ORDER BY code ASC, id ASC",
    )
    .fetch_all(pool)
    .await?)
}

pub(in crate::modules::employees) async fn find_id_by_nip(
    pool: &PgPool,
    nip: &str,
) -> Result<Option<Uuid>, AppError> {
    Ok(
        sqlx::query_scalar("SELECT id FROM employees WHERE nip = $1 AND deleted_at IS NULL")
            .bind(nip)
            .fetch_optional(pool)
            .await?,
    )
}

pub(in crate::modules::employees) async fn find_id_by_nuptk(
    pool: &PgPool,
    nuptk: &str,
) -> Result<Option<Uuid>, AppError> {
    Ok(
        sqlx::query_scalar("SELECT id FROM employees WHERE nuptk = $1 AND deleted_at IS NULL")
            .bind(nuptk)
            .fetch_optional(pool)
            .await?,
    )
}

pub(in crate::modules::employees) async fn find_id_by_user_id(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    Ok(
        sqlx::query_scalar("SELECT id FROM employees WHERE user_id = $1 AND deleted_at IS NULL")
            .bind(user_id)
            .fetch_optional(pool)
            .await?,
    )
}
