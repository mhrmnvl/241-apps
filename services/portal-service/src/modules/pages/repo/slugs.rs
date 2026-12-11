use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::shared::visibility::advisory_lock_key;

fn escape_prefix_like(base: &str) -> String {
    let mut out = String::with_capacity(base.len() + 2);
    for ch in base.chars() {
        if matches!(ch, '\\' | '%' | '_') {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push_str("-%");
    out
}

pub(crate) async fn acquire_page_slug_lock_tx(
    tx: &mut Transaction<'_, Postgres>,
    key: &str,
) -> Result<(), AppError> {
    let lock_key = advisory_lock_key("page_slug", key);
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(lock_key)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(crate) async fn find_taken_page_slugs_tx(
    tx: &mut Transaction<'_, Postgres>,
    base: &str,
) -> Result<Vec<String>, AppError> {
    if base.len() <= 200 {
        let pattern = escape_prefix_like(base);
        let rows: Vec<String> = sqlx::query_scalar(
            "SELECT slug FROM portal_pages
             WHERE slug = $1 OR slug LIKE $2 ESCAPE '\\'
             UNION
             SELECT slug FROM portal_page_slug_history
             WHERE slug = $1 OR slug LIKE $2 ESCAPE '\\'",
        )
        .bind(base)
        .bind(pattern)
        .fetch_all(&mut **tx)
        .await?;
        return Ok(rows);
    }
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT slug FROM portal_pages
         UNION
         SELECT slug FROM portal_page_slug_history",
    )
    .fetch_all(&mut **tx)
    .await?;
    Ok(rows)
}

pub(crate) async fn assert_explicit_slug_available_tx(
    tx: &mut Transaction<'_, Postgres>,
    new_slug: &str,
    page_id: Uuid,
) -> Result<(), AppError> {
    let taken_in_pages: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM portal_pages WHERE slug = $1 AND id <> $2)",
    )
    .bind(new_slug)
    .bind(page_id)
    .fetch_one(&mut **tx)
    .await?;
    if taken_in_pages {
        return Err(AppError::conflict(
            "DUPLICATE_SLUG",
            "Slug halaman sudah digunakan",
        ));
    }
    let taken_in_history: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM portal_page_slug_history WHERE slug = $1 AND page_id <> $2)",
    )
    .bind(new_slug)
    .bind(page_id)
    .fetch_one(&mut **tx)
    .await?;
    if taken_in_history {
        return Err(AppError::conflict(
            "DUPLICATE_SLUG",
            "Slug halaman sudah digunakan oleh riwayat slug halaman lain",
        ));
    }
    Ok(())
}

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
