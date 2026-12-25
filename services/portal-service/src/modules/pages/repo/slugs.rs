use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

pub(crate) async fn delete_slug_history_entry_tx(
    tx: &mut Transaction<'_, Postgres>,
    slug: &str,
) -> Result<(), AppError> {
    sqlx::query("DELETE FROM portal_page_slug_history WHERE slug = $1")
        .bind(slug)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(crate) async fn upsert_slug_history_tx(
    tx: &mut Transaction<'_, Postgres>,
    page_id: Uuid,
    old_slug: &str,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO portal_page_slug_history (page_id, slug)
         VALUES ($1, $2)
         ON CONFLICT (slug) DO UPDATE SET page_id = EXCLUDED.page_id",
    )
    .bind(page_id)
    .bind(old_slug)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn find_redirect_slug(
    pool: &PgPool,
    old_slug: &str,
    now: Timestamp,
) -> Result<Option<String>, AppError> {
    let slug: Option<String> = sqlx::query_scalar(
        "SELECT p.slug
         FROM portal_page_slug_history h
         INNER JOIN portal_pages p ON p.id = h.page_id
         WHERE h.slug = $2
           AND p.deleted_at IS NULL
           AND p.status IN ('SCHEDULED', 'PUBLISHED')
           AND p.published_at IS NOT NULL
           AND p.published_at <= $1
         LIMIT 1",
    )
    .bind(jiff_sqlx::Timestamp::from(now))
    .bind(old_slug)
    .fetch_optional(pool)
    .await?;
    Ok(slug)
}
