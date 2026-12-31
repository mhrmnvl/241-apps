use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

fn assert_all_found(expected: usize, affected: u64) -> Result<(), AppError> {
    let expected = u64::try_from(expected).unwrap_or(u64::MAX);
    if affected == expected {
        return Ok(());
    }
    Err(AppError::not_found("CALENDAR_ENTRIES_NOT_FOUND")
        .with("missing", expected.saturating_sub(affected))
        .with("expected", expected))
}

pub(crate) async fn soft_delete_tx(pool: &PgPool, unique_ids: &[Uuid]) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let affected = sqlx::query(
        "UPDATE academic_calendars
         SET deleted_at = now()
         WHERE id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(unique_ids)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    assert_all_found(unique_ids.len(), affected)?;
    tx.commit().await?;
    Ok(())
}

pub(crate) async fn set_public_tx(
    pool: &PgPool,
    unique_ids: &[Uuid],
    is_public: bool,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let affected = sqlx::query(
        "UPDATE academic_calendars
         SET is_public = $2
         WHERE id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(unique_ids)
    .bind(is_public)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    assert_all_found(unique_ids.len(), affected)?;
    tx.commit().await?;
    Ok(())
}
