use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::shared::visibility::PostType;

pub(crate) async fn delete_slug_history_entry_tx(
    tx: &mut Transaction<'_, Postgres>,
    post_type: PostType,
    slug: &str,
) -> Result<(), AppError> {
    sqlx::query("DELETE FROM portal_post_slug_history WHERE type = $1 AND slug = $2")
        .bind(post_type.as_str())
        .bind(slug)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(crate) async fn upsert_slug_history_tx(
    tx: &mut Transaction<'_, Postgres>,
    post_id: Uuid,
    post_type: PostType,
    old_slug: &str,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO portal_post_slug_history (post_id, type, slug)
         VALUES ($1, $2, $3)
         ON CONFLICT (type, slug) DO UPDATE SET post_id = EXCLUDED.post_id",
    )
    .bind(post_id)
    .bind(post_type.as_str())
    .bind(old_slug)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn find_redirect_slug(
    pool: &PgPool,
    post_type: PostType,
    old_slug: &str,
    now: Timestamp,
) -> Result<Option<String>, AppError> {
    let slug: Option<String> = sqlx::query_scalar(
        "SELECT p.slug
         FROM portal_post_slug_history h
         INNER JOIN portal_posts p ON p.id = h.post_id
         WHERE h.type = $1
           AND h.slug = $2
           AND p.deleted_at IS NULL
           AND p.status IN ('SCHEDULED', 'PUBLISHED')
           AND p.published_at IS NOT NULL
           AND p.published_at <= $3
         LIMIT 1",
    )
    .bind(post_type.as_str())
    .bind(old_slug)
    .bind(jiff_sqlx::Timestamp::from(now))
    .fetch_optional(pool)
    .await?;
    Ok(slug)
}
