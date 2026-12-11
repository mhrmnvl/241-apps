use std::collections::HashSet;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::{BASE_SELECT, DocumentTypeDbRow};
use crate::modules::document_types::domain::DocumentTypeRow;

async fn query_list(
    pool: &PgPool,
    where_clause: &'static str,
) -> Result<Vec<DocumentTypeRow>, AppError> {
    let sql = format!(
        "{BASE_SELECT} {where_clause} GROUP BY dt.id ORDER BY dt.sort_order ASC, dt.name ASC, dt.id ASC"
    );
    let rows: Vec<DocumentTypeDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(DocumentTypeRow::try_from).collect()
}

pub(in crate::modules::document_types) async fn find_all(
    pool: &PgPool,
) -> Result<Vec<DocumentTypeRow>, AppError> {
    query_list(pool, "").await
}

pub(in crate::modules::document_types) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<DocumentTypeRow>, AppError> {
    let sql = format!("{BASE_SELECT} WHERE dt.id = $1 GROUP BY dt.id");
    let row: Option<DocumentTypeDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.map(DocumentTypeRow::try_from).transpose()
}

pub async fn list_active_document_types(pool: &PgPool) -> Result<Vec<DocumentTypeRow>, AppError> {
    query_list(pool, "WHERE dt.is_active = true").await
}

pub async fn list_required_active_type_ids(pool: &PgPool) -> Result<Vec<Uuid>, AppError> {
    let ids = sqlx::query_scalar(
        "SELECT id FROM admission_document_types \
         WHERE is_active = true AND requirement = 'REQUIRED' \
         ORDER BY sort_order ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(ids)
}

pub async fn find_active_by_code(
    pool: &PgPool,
    code: &str,
) -> Result<Option<DocumentTypeRow>, AppError> {
    let sql = format!("{BASE_SELECT} WHERE dt.code = $1 AND dt.is_active = true GROUP BY dt.id");
    let row: Option<DocumentTypeDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(code)
        .fetch_optional(pool)
        .await?;
    row.map(DocumentTypeRow::try_from).transpose()
}

pub async fn list_document_types_for_review(
    pool: &PgPool,
) -> Result<Vec<DocumentTypeRow>, AppError> {
    query_list(
        pool,
        "WHERE dt.is_active = true AND dt.requirement <> 'LATER'",
    )
    .await
}

pub(in crate::modules::document_types) async fn name_taken(
    pool: &PgPool,
    name: &str,
    except_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let found: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM admission_document_types \
         WHERE LOWER(name) = LOWER($1) AND ($2::uuid IS NULL OR id <> $2) LIMIT 1",
    )
    .bind(name)
    .bind(except_id)
    .fetch_optional(pool)
    .await?;
    Ok(found.is_some())
}

pub(in crate::modules::document_types) async fn find_all_codes(
    pool: &PgPool,
) -> Result<HashSet<String>, AppError> {
    let codes: Vec<String> = sqlx::query_scalar("SELECT code FROM admission_document_types")
        .fetch_all(pool)
        .await?;
    Ok(codes.into_iter().collect())
}

pub(in crate::modules::document_types) async fn max_sort_order(
    pool: &PgPool,
) -> Result<i32, AppError> {
    let max_order: Option<i32> =
        sqlx::query_scalar("SELECT MAX(sort_order) FROM admission_document_types")
            .fetch_one(pool)
            .await?;
    Ok(max_order.unwrap_or(0))
}

pub(in crate::modules::document_types) async fn find_submitted_application_ids(
    pool: &PgPool,
) -> Result<Vec<Uuid>, AppError> {
    let ids = sqlx::query_scalar(
        "SELECT id FROM admission_applications \
         WHERE status = 'SUBMITTED' AND deleted_at IS NULL \
         ORDER BY id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(ids)
}
