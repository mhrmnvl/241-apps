use platform_core::error::AppError;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use super::queries::{ReportCardRow, find_by_id};

pub(crate) async fn set_published_with_snapshot(
    pool: &PgPool,
    id: Uuid,
    snapshot: Option<&Value>,
) -> Result<Option<ReportCardRow>, AppError> {
    let updated = sqlx::query(
        "UPDATE report_cards \
         SET is_published = TRUE, rapor_snapshot = $1, updated_at = NOW() \
         WHERE id = $2 AND deleted_at IS NULL",
    )
    .bind(snapshot)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if updated == 0 {
        return Ok(None);
    }
    find_by_id(pool, id).await
}

pub(crate) async fn set_unpublished_clear_snapshot(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ReportCardRow>, AppError> {
    let updated = sqlx::query(
        "UPDATE report_cards \
         SET is_published = FALSE, rapor_snapshot = NULL, updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if updated == 0 {
        return Ok(None);
    }
    find_by_id(pool, id).await
}

pub(crate) async fn set_bulk_published_tx(
    pool: &PgPool,
    items: &[(Uuid, Option<Value>)],
) -> Result<usize, AppError> {
    if items.is_empty() {
        return Ok(0);
    }
    let mut tx = pool.begin().await?;
    let mut published = 0_usize;
    for (card_id, snapshot) in items {
        let rows = sqlx::query(
            "UPDATE report_cards \
             SET is_published = TRUE, rapor_snapshot = $1, updated_at = NOW() \
             WHERE id = $2 AND deleted_at IS NULL",
        )
        .bind(snapshot)
        .bind(card_id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if rows > 0 {
            published += 1;
        }
    }
    tx.commit().await?;
    Ok(published)
}

pub(crate) async fn set_bulk_unpublished_clear_snapshots(
    pool: &PgPool,
    enrollment_ids: &[Uuid],
) -> Result<i64, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(0);
    }
    let rows = sqlx::query(
        "UPDATE report_cards \
         SET is_published = FALSE, rapor_snapshot = NULL, updated_at = NOW() \
         WHERE enrollment_id = ANY($1) AND is_published = TRUE AND deleted_at IS NULL",
    )
    .bind(enrollment_ids)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(i64::try_from(rows).unwrap_or(i64::MAX))
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let rows = sqlx::query(
        "UPDATE report_cards \
         SET deleted_at = NOW(), updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(rows > 0)
}
