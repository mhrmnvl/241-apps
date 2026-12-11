use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::domain::{
    CreateSimpleListRequest, SimpleListItemDto, SimpleListSummaryDto, UpdateSimpleListRequest,
};
use super::kind::SimpleListKind;

const COLS: &str = "id, name, sort_order, is_active, deleted_at";
const ORDER_BY: &str = "ORDER BY sort_order ASC, name ASC, id ASC";

#[derive(FromRow)]
pub(super) struct SimpleListRow {
    id: Uuid,
    name: String,
    sort_order: i32,
    is_active: bool,
    deleted_at: Option<DateTime<Utc>>,
}

impl SimpleListRow {
    pub(super) fn into_item(self) -> SimpleListItemDto {
        SimpleListItemDto {
            id: self.id,
            name: self.name,
            sort_order: self.sort_order,
            is_active: self.is_active,
        }
    }

    pub(super) fn into_summary(self) -> SimpleListSummaryDto {
        SimpleListSummaryDto {
            id: self.id,
            name: self.name,
            is_active: self.is_active && self.deleted_at.is_none(),
        }
    }
}

fn search_pattern(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"))
}

pub(super) async fn list_paged(
    pool: &PgPool,
    kind: SimpleListKind,
    search: Option<&str>,
    is_active: Option<bool>,
    page: NormalizedPagination,
) -> Result<(Vec<SimpleListRow>, i64), AppError> {
    let table = kind.table_name();
    let pattern = search_pattern(search);
    let filter = "WHERE deleted_at IS NULL \
                  AND ($1::bool IS NULL OR is_active = $1) \
                  AND ($2::text IS NULL OR name ILIKE $2)";

    let count_sql = format!("SELECT COUNT(*) FROM {table} {filter}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(is_active)
        .bind(&pattern)
        .fetch_one(pool)
        .await?;

    let select_sql = format!("SELECT {COLS} FROM {table} {filter} {ORDER_BY} LIMIT $3 OFFSET $4");
    let rows: Vec<SimpleListRow> = sqlx::query_as(sqlx::AssertSqlSafe(select_sql))
        .bind(is_active)
        .bind(&pattern)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;

    Ok((rows, total))
}

pub(super) async fn find_by_id(
    pool: &PgPool,
    kind: SimpleListKind,
    id: Uuid,
) -> Result<Option<SimpleListRow>, AppError> {
    let table = kind.table_name();
    let sql = format!("SELECT {COLS} FROM {table} WHERE id = $1 AND deleted_at IS NULL");
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

pub(super) async fn find_any_by_id(
    pool: &PgPool,
    kind: SimpleListKind,
    id: Uuid,
) -> Result<Option<SimpleListRow>, AppError> {
    let table = kind.table_name();
    let sql = format!("SELECT {COLS} FROM {table} WHERE id = $1");
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

pub(super) async fn find_many_by_ids(
    pool: &PgPool,
    kind: SimpleListKind,
    ids: &[Uuid],
) -> Result<Vec<SimpleListRow>, AppError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let table = kind.table_name();
    let sql = format!("SELECT {COLS} FROM {table} WHERE id = ANY($1) {ORDER_BY}");
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(ids)
        .fetch_all(pool)
        .await?)
}

pub(super) async fn find_active(
    pool: &PgPool,
    kind: SimpleListKind,
) -> Result<Vec<SimpleListRow>, AppError> {
    let table = kind.table_name();
    let sql = format!(
        "SELECT {COLS} FROM {table} WHERE deleted_at IS NULL AND is_active = true {ORDER_BY}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await?)
}

pub(super) async fn exists_by_name_ci(
    pool: &PgPool,
    kind: SimpleListKind,
    name: &str,
    exclude_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let table = kind.table_name();
    let sql = format!(
        "SELECT EXISTS(SELECT 1 FROM {table} WHERE deleted_at IS NULL \
         AND LOWER(name) = LOWER($1) AND ($2::uuid IS NULL OR id <> $2))"
    );
    Ok(sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(name)
        .bind(exclude_id)
        .fetch_one(pool)
        .await?)
}

pub(super) async fn create(
    pool: &PgPool,
    kind: SimpleListKind,
    input: &CreateSimpleListRequest,
) -> Result<SimpleListRow, AppError> {
    let table = kind.table_name();
    let sql = format!(
        "INSERT INTO {table} (name, sort_order, is_active) VALUES ($1, $2, $3) RETURNING {COLS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(&input.name)
        .bind(input.sort_order.unwrap_or(0))
        .bind(input.is_active.unwrap_or(true))
        .fetch_one(pool)
        .await?)
}

pub(super) async fn update(
    pool: &PgPool,
    kind: SimpleListKind,
    id: Uuid,
    input: &UpdateSimpleListRequest,
) -> Result<Option<SimpleListRow>, AppError> {
    let table = kind.table_name();
    let sql = format!(
        "UPDATE {table} SET name = COALESCE($2, name), sort_order = COALESCE($3, sort_order), \
         is_active = COALESCE($4, is_active) WHERE id = $1 AND deleted_at IS NULL RETURNING {COLS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(&input.name)
        .bind(input.sort_order)
        .bind(input.is_active)
        .fetch_optional(pool)
        .await?)
}

pub(super) async fn soft_delete(
    pool: &PgPool,
    kind: SimpleListKind,
    id: Uuid,
) -> Result<bool, AppError> {
    let table = kind.table_name();
    let sql = format!("UPDATE {table} SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL");
    let affected = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected();
    Ok(affected > 0)
}
