use jiff::Timestamp;
use serde::Deserialize;
use service_kit::error::AppError;
use sqlx::{AssertSqlSafe, PgPool, Postgres, Transaction};
use utoipa::ToSchema;
use uuid::Uuid;

use super::schedule::validate_schedule_time;
use super::table::{ContentRow, ContentTable, find_by_id};
use crate::shared::visibility::ContentStatus;
use crate::state::PortalState;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublishContentRequest {
    pub version: i32,
    pub scheduled_at: Option<Timestamp>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ContentVersionRequest {
    pub version: i32,
}

pub(crate) enum LifecycleStep {
    Publish(PublishContentRequest),
    Unpublish(ContentVersionRequest),
    Archive(ContentVersionRequest),
    Delete,
    Restore,
}

pub(crate) async fn lock_version_tx(
    tx: &mut Transaction<'_, Postgres>,
    table: ContentTable,
    id: Uuid,
    expected_version: i32,
) -> Result<(), AppError> {
    let sql = format!(
        "SELECT version FROM {} WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
        table.name()
    );
    let version: i32 = sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| table.not_found())?;
    if version != expected_version {
        return Err(AppError::conflict("CONCURRENT_MODIFICATION"));
    }
    Ok(())
}

async fn set_publication_tx(
    tx: &mut Transaction<'_, Postgres>,
    table: ContentTable,
    id: Uuid,
    status: ContentStatus,
    published_at: Option<Timestamp>,
    scheduled_at: Option<Timestamp>,
) -> Result<(), AppError> {
    let sql = format!(
        "UPDATE {}
         SET status = $2, published_at = $3, scheduled_at = $4, version = version + 1
         WHERE id = $1",
        table.name()
    );
    sqlx::query(AssertSqlSafe(sql))
        .bind(id)
        .bind(status)
        .bind(published_at.map(jiff_sqlx::Timestamp::from))
        .bind(scheduled_at.map(jiff_sqlx::Timestamp::from))
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn archive_tx(
    tx: &mut Transaction<'_, Postgres>,
    table: ContentTable,
    id: Uuid,
) -> Result<(), AppError> {
    let sql = format!(
        "UPDATE {} SET status = 'ARCHIVED', version = version + 1 WHERE id = $1",
        table.name()
    );
    sqlx::query(AssertSqlSafe(sql))
        .bind(id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn delete_tx(
    tx: &mut Transaction<'_, Postgres>,
    table: ContentTable,
    id: Uuid,
) -> Result<(), AppError> {
    let sql = format!(
        "UPDATE {} SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL",
        table.name()
    );
    let deleted = sqlx::query(AssertSqlSafe(sql))
        .bind(id)
        .execute(&mut **tx)
        .await?;
    if deleted.rows_affected() == 0 {
        return Err(table.not_found());
    }
    Ok(())
}

async fn restore_tx(
    tx: &mut Transaction<'_, Postgres>,
    table: ContentTable,
    id: Uuid,
) -> Result<(), AppError> {
    let sql = format!(
        "SELECT deleted_at IS NOT NULL FROM {} WHERE id = $1 FOR UPDATE",
        table.name()
    );
    let is_deleted: bool = sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| table.not_found())?;
    if !is_deleted {
        return Err(table.not_deleted());
    }
    let sql = format!(
        "UPDATE {} SET deleted_at = NULL, version = version + 1 WHERE id = $1",
        table.name()
    );
    sqlx::query(AssertSqlSafe(sql))
        .bind(id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn take_step_tx(
    tx: &mut Transaction<'_, Postgres>,
    table: ContentTable,
    id: Uuid,
    step: LifecycleStep,
) -> Result<(), AppError> {
    match step {
        LifecycleStep::Publish(input) => {
            let to = validate_schedule_time(input.scheduled_at, Timestamp::now())?;
            lock_version_tx(tx, table, id, input.version).await?;
            let published_at = Some(to.published_at);
            set_publication_tx(tx, table, id, to.status, published_at, to.scheduled_at).await
        }
        LifecycleStep::Unpublish(input) => {
            lock_version_tx(tx, table, id, input.version).await?;
            set_publication_tx(tx, table, id, ContentStatus::Draft, None, None).await
        }
        LifecycleStep::Archive(input) => {
            lock_version_tx(tx, table, id, input.version).await?;
            archive_tx(tx, table, id).await
        }
        LifecycleStep::Delete => delete_tx(tx, table, id).await,
        LifecycleStep::Restore => restore_tx(tx, table, id).await,
    }
}

pub(crate) async fn take_step<R: ContentRow>(
    state: &PortalState,
    id: Uuid,
    step: LifecycleStep,
) -> Result<R, AppError> {
    let mut tx = state.pool.begin().await?;
    take_step_tx(&mut tx, R::TABLE, id, step).await?;
    let row = find_by_id(&mut *tx, id).await?;
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(row)
}

pub(crate) async fn normalize_due_scheduled(
    pool: &PgPool,
    table: ContentTable,
    now: Timestamp,
) -> Result<u64, AppError> {
    let sql = format!(
        "UPDATE {}
         SET status = 'PUBLISHED'
         WHERE deleted_at IS NULL AND status = 'SCHEDULED' AND published_at <= $1",
        table.name()
    );
    let opened = sqlx::query(AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .execute(pool)
        .await?;
    Ok(opened.rows_affected())
}
