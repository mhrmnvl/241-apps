use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

pub(crate) async fn set_public(
    pool: &PgPool,
    ids: &[Uuid],
    is_public: bool,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let affected = sqlx::query(
        "UPDATE student_achievements SET is_public = $2, updated_at = now()
         WHERE id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(ids)
    .bind(is_public)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if usize::try_from(affected) != Ok(ids.len()) {
        return Err(AppError::not_found("ACHIEVEMENT_NOT_FOUND"));
    }
    tx.commit().await?;
    Ok(())
}
