use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::{DownloadDbRow, SELECT_COLUMNS};
use crate::modules::downloads::domain::DownloadRow;

pub(in crate::modules::downloads) async fn find_all(
    pool: &PgPool,
) -> Result<Vec<DownloadRow>, AppError> {
    let sql = format!("{SELECT_COLUMNS} ORDER BY sort_order ASC, title ASC, id ASC");
    let rows: Vec<DownloadDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(DownloadRow::from).collect())
}

pub(in crate::modules::downloads) async fn find_active(
    pool: &PgPool,
) -> Result<Vec<DownloadRow>, AppError> {
    let sql = format!(
        "{SELECT_COLUMNS} WHERE is_active = true ORDER BY sort_order ASC, title ASC, id ASC"
    );
    let rows: Vec<DownloadDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(DownloadRow::from).collect())
}

pub(in crate::modules::downloads) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<DownloadRow>, AppError> {
    let sql = format!("{SELECT_COLUMNS} WHERE id = $1");
    let row: Option<DownloadDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(DownloadRow::from))
}

pub(in crate::modules::downloads) async fn title_taken(
    pool: &PgPool,
    title: &str,
    except_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let found: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM admission_downloads \
         WHERE LOWER(title) = LOWER($1) AND ($2::uuid IS NULL OR id <> $2) LIMIT 1",
    )
    .bind(title)
    .bind(except_id)
    .fetch_optional(pool)
    .await?;
    Ok(found.is_some())
}

pub(in crate::modules::downloads) async fn max_sort_order(pool: &PgPool) -> Result<i32, AppError> {
    let max_order: Option<i32> =
        sqlx::query_scalar("SELECT MAX(sort_order) FROM admission_downloads")
            .fetch_one(pool)
            .await?;
    Ok(max_order.unwrap_or(0))
}
