use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::shared::visibility::{PostType, advisory_lock_key};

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

pub(crate) async fn acquire_post_slug_lock_tx(
    tx: &mut Transaction<'_, Postgres>,
    post_type: PostType,
    key: &str,
) -> Result<(), AppError> {
    let lock_key = advisory_lock_key("post_slug", &format!("{}:{key}", post_type.as_str()));
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(lock_key)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(crate) async fn find_taken_post_slugs_tx(
    tx: &mut Transaction<'_, Postgres>,
    post_type: PostType,
    base: &str,
) -> Result<Vec<String>, AppError> {
    let type_str = post_type.as_str();
    if base.len() <= 200 {
        let pattern = escape_prefix_like(base);
        let rows: Vec<String> = sqlx::query_scalar(
            "SELECT slug FROM portal_posts
             WHERE type = $1 AND (slug = $2 OR slug LIKE $3 ESCAPE '\\')
             UNION
             SELECT slug FROM portal_post_slug_history
             WHERE type = $1 AND (slug = $2 OR slug LIKE $3 ESCAPE '\\')",
        )
        .bind(type_str)
        .bind(base)
        .bind(pattern)
        .fetch_all(&mut **tx)
        .await?;
        return Ok(rows);
    }
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT slug FROM portal_posts WHERE type = $1
         UNION
         SELECT slug FROM portal_post_slug_history WHERE type = $1",
    )
    .bind(type_str)
    .fetch_all(&mut **tx)
    .await?;
    Ok(rows)
}

pub(crate) async fn assert_explicit_slug_available_tx(
    tx: &mut Transaction<'_, Postgres>,
    post_type: PostType,
    new_slug: &str,
    post_id: Uuid,
) -> Result<(), AppError> {
    let type_str = post_type.as_str();
    let taken_in_posts: bool = sqlx::query_scalar(
        "SELECT EXISTS(
           SELECT 1 FROM portal_posts WHERE type = $1 AND slug = $2 AND id <> $3
         )",
    )
    .bind(type_str)
    .bind(new_slug)
    .bind(post_id)
    .fetch_one(&mut **tx)
    .await?;
    if taken_in_posts {
        return Err(AppError::conflict(
            "DUPLICATE_SLUG",
            "Slug konten sudah digunakan",
        ));
    }

    let taken_in_history: bool = sqlx::query_scalar(
        "SELECT EXISTS(
           SELECT 1 FROM portal_post_slug_history WHERE type = $1 AND slug = $2 AND post_id <> $3
         )",
    )
    .bind(type_str)
    .bind(new_slug)
    .bind(post_id)
    .fetch_one(&mut **tx)
    .await?;
    if taken_in_history {
        return Err(AppError::conflict(
            "DUPLICATE_SLUG",
            "Slug konten sudah digunakan oleh riwayat slug konten lain",
        ));
    }
    Ok(())
}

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
