use serde_json::Value;
use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::queries::{ReportCardRow, find_by_id};
use crate::shared::classroom_lock::guard_class_tx;

#[derive(Debug, Clone, Copy)]
pub(crate) struct ClassKey {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
}

pub(crate) async fn ensure_publishable(
    db: impl sqlx::PgExecutor<'_>,
    class: ClassKey,
) -> Result<(), AppError> {
    let pending: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM teaching_assignment_closures
         WHERE classroom_id = $1 AND semester_id = $2 AND status = 'PENDING')",
    )
    .bind(class.classroom_id)
    .bind(class.semester_id)
    .fetch_one(db)
    .await?;
    if pending {
        return Err(AppError::conflict("CLASS_REMOVAL_PENDING"));
    }
    Ok(())
}

pub(crate) async fn set_published_with_snapshot(
    pool: &PgPool,
    class: ClassKey,
    id: Uuid,
    snapshot: Option<&Value>,
) -> Result<Option<ReportCardRow>, AppError> {
    let mut tx = pool.begin().await?;
    guard_class_tx(&mut tx, class.classroom_id, class.semester_id).await?;
    ensure_publishable(&mut *tx, class).await?;
    let updated = sqlx::query(
        "UPDATE report_cards \
         SET is_published = TRUE, print_snapshot = $1, updated_at = now() \
         WHERE id = $2 AND deleted_at IS NULL",
    )
    .bind(snapshot)
    .bind(id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    tx.commit().await?;
    if updated == 0 {
        return Ok(None);
    }
    find_by_id(pool, id).await
}

pub(crate) async fn set_unpublished_clear_snapshot(
    pool: &PgPool,
    class: Option<ClassKey>,
    id: Uuid,
) -> Result<Option<ReportCardRow>, AppError> {
    let mut tx = pool.begin().await?;
    if let Some(class) = class {
        guard_class_tx(&mut tx, class.classroom_id, class.semester_id).await?;
    }
    let updated = sqlx::query(
        "UPDATE report_cards \
         SET is_published = FALSE, print_snapshot = NULL, updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    tx.commit().await?;
    if updated == 0 {
        return Ok(None);
    }
    find_by_id(pool, id).await
}

pub(crate) async fn set_bulk_published_tx(
    pool: &PgPool,
    class: ClassKey,
    items: &[(Uuid, Option<Value>)],
) -> Result<usize, AppError> {
    if items.is_empty() {
        return Ok(0);
    }
    let mut tx = pool.begin().await?;
    guard_class_tx(&mut tx, class.classroom_id, class.semester_id).await?;
    ensure_publishable(&mut *tx, class).await?;
    let mut published = 0_usize;
    for (card_id, snapshot) in items {
        let rows = sqlx::query(
            "UPDATE report_cards \
             SET is_published = TRUE, print_snapshot = $1, updated_at = now() \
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
    class: ClassKey,
    enrollment_ids: &[Uuid],
) -> Result<i64, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(0);
    }
    let mut tx = pool.begin().await?;
    guard_class_tx(&mut tx, class.classroom_id, class.semester_id).await?;
    let rows = sqlx::query(
        "UPDATE report_cards \
         SET is_published = FALSE, print_snapshot = NULL, updated_at = now() \
         WHERE enrollment_id = ANY($1) AND is_published = TRUE AND deleted_at IS NULL",
    )
    .bind(enrollment_ids)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    tx.commit().await?;
    Ok(i64::try_from(rows).unwrap_or(i64::MAX))
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let rows = sqlx::query(
        "UPDATE report_cards \
         SET deleted_at = now(), updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(rows > 0)
}
