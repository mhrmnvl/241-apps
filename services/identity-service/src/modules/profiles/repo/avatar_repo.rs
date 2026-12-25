use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn replace_avatar_file(
    pool: &PgPool,
    user_id: Uuid,
    filename: &str,
    original_name: &str,
    mime_type: &str,
    size_bytes: i32,
    storage_key: &str,
) -> Result<Option<String>, AppError> {
    let mut tx = pool.begin().await?;
    let prev: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT f.id, f.storage_key FROM profiles p JOIN files f ON f.id = p.avatar_file_id WHERE p.user_id = $1 AND f.deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?;

    let category_id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM file_categories WHERE code = 'PROFILE_AVATAR'")
            .fetch_optional(&mut *tx)
            .await?;

    let new_file_id: Uuid = sqlx::query_scalar(
        "INSERT INTO files (category_id, uploaded_by_id, filename, original_name, mime_type, size_bytes, storage_key)
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(category_id)
    .bind(user_id)
    .bind(filename)
    .bind(original_name)
    .bind(mime_type)
    .bind(size_bytes)
    .bind(storage_key)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query("UPDATE profiles SET avatar_file_id = $1 WHERE user_id = $2")
        .bind(new_file_id)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    if let Some((old_id, _)) = &prev {
        sqlx::query("UPDATE files SET deleted_at = now() WHERE id = $1")
            .bind(*old_id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(prev.map(|(_, k)| k))
}

pub async fn clear_avatar_file(pool: &PgPool, user_id: Uuid) -> Result<Option<String>, AppError> {
    let mut tx = pool.begin().await?;
    let prev: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT f.id, f.storage_key FROM profiles p JOIN files f ON f.id = p.avatar_file_id WHERE p.user_id = $1 AND f.deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?;
    sqlx::query("UPDATE profiles SET avatar_file_id = NULL WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    if let Some((old_id, _)) = &prev {
        sqlx::query("UPDATE files SET deleted_at = now() WHERE id = $1")
            .bind(*old_id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(prev.map(|(_, k)| k))
}
