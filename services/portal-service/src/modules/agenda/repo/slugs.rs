use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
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

pub(crate) async fn acquire_agenda_slug_lock_tx(
    tx: &mut Transaction<'_, Postgres>,
    key: &str,
) -> Result<(), AppError> {
    let lock_key = advisory_lock_key("agenda_slug", key);
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(lock_key)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(crate) async fn find_taken_agenda_slugs_tx(
    tx: &mut Transaction<'_, Postgres>,
    base: &str,
) -> Result<Vec<String>, AppError> {
    if base.len() <= 200 {
        let pattern = escape_prefix_like(base);
        let rows: Vec<String> = sqlx::query_scalar(
            "SELECT slug FROM portal_agenda_entries
             WHERE slug = $1 OR slug LIKE $2 ESCAPE '\\'",
        )
        .bind(base)
        .bind(pattern)
        .fetch_all(&mut **tx)
        .await?;
        return Ok(rows);
    }
    let rows: Vec<String> = sqlx::query_scalar("SELECT slug FROM portal_agenda_entries")
        .fetch_all(&mut **tx)
        .await?;
    Ok(rows)
}

pub(crate) async fn assert_explicit_slug_available_tx(
    tx: &mut Transaction<'_, Postgres>,
    new_slug: &str,
    agenda_id: Uuid,
) -> Result<(), AppError> {
    let taken: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM portal_agenda_entries WHERE slug = $1 AND id <> $2)",
    )
    .bind(new_slug)
    .bind(agenda_id)
    .fetch_one(&mut **tx)
    .await?;
    if taken {
        return Err(AppError::conflict(
            "DUPLICATE_SLUG",
            "Slug agenda sudah digunakan",
        ));
    }
    Ok(())
}
