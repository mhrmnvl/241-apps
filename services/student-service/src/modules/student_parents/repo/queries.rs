use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{SELECT_LINK_ROW_SQL, StudentParentRow};
use crate::modules::student_parents::domain::{ListStudentParentsFilter, ParentRelation};

const LIST_FILTER_SQL: &str = " AND ($1::uuid IS NULL OR sp.student_id = $1) \
    AND ($2::uuid IS NULL OR sp.parent_id = $2) \
    AND ($3::text IS NULL OR sp.relation = $3) \
    AND ($4::bool IS NULL OR sp.is_primary = $4)";

const COUNT_LINKS_SQL: &str = "SELECT COUNT(*)::bigint \
    FROM student_parents sp \
    JOIN students s ON s.id = sp.student_id \
    JOIN parents p ON p.id = sp.parent_id \
    WHERE sp.deleted_at IS NULL \
      AND s.deleted_at IS NULL \
      AND p.deleted_at IS NULL \
      AND ($1::uuid IS NULL OR sp.student_id = $1) \
      AND ($2::uuid IS NULL OR sp.parent_id = $2) \
      AND ($3::text IS NULL OR sp.relation = $3) \
      AND ($4::bool IS NULL OR sp.is_primary = $4)";

pub(crate) async fn list_paginated(
    pool: &PgPool,
    filter: &ListStudentParentsFilter,
    page: NormalizedPagination,
) -> Result<(Vec<StudentParentRow>, i64), AppError> {
    let relation = filter.relation.map(ParentRelation::as_str);
    let sql = format!(
        "{SELECT_LINK_ROW_SQL}{LIST_FILTER_SQL} \
         ORDER BY sp.is_primary DESC, sp.relation ASC, sp.id ASC \
         LIMIT $5 OFFSET $6"
    );

    let rows = sqlx::query_as::<_, StudentParentRow>(sqlx::AssertSqlSafe(sql))
        .bind(filter.student_id)
        .bind(filter.parent_id)
        .bind(relation)
        .bind(filter.is_primary)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;

    let total: i64 = sqlx::query_scalar(COUNT_LINKS_SQL)
        .bind(filter.student_id)
        .bind(filter.parent_id)
        .bind(relation)
        .bind(filter.is_primary)
        .fetch_one(pool)
        .await?;

    Ok((rows, total))
}

pub(crate) async fn list_all_matching(
    pool: &PgPool,
    filter: &ListStudentParentsFilter,
) -> Result<Vec<StudentParentRow>, AppError> {
    let relation = filter.relation.map(ParentRelation::as_str);
    let sql = format!(
        "{SELECT_LINK_ROW_SQL}{LIST_FILTER_SQL} \
         ORDER BY sp.is_primary DESC, sp.relation ASC, sp.id ASC"
    );

    let rows = sqlx::query_as::<_, StudentParentRow>(sqlx::AssertSqlSafe(sql))
        .bind(filter.student_id)
        .bind(filter.parent_id)
        .bind(relation)
        .bind(filter.is_primary)
        .fetch_all(pool)
        .await?;

    Ok(rows)
}

pub(crate) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<StudentParentRow>, AppError> {
    let sql = format!("{SELECT_LINK_ROW_SQL} AND sp.id = $1");
    let row = sqlx::query_as::<_, StudentParentRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub(super) async fn find_by_id_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<StudentParentRow>, AppError> {
    let sql = format!("{SELECT_LINK_ROW_SQL} AND sp.id = $1");
    let row = sqlx::query_as::<_, StudentParentRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    Ok(row)
}

pub(super) async fn find_live_link_student_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let student_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT sp.student_id \
         FROM student_parents sp \
         JOIN students s ON s.id = sp.student_id \
         JOIN parents p ON p.id = sp.parent_id \
         WHERE sp.id = $1 \
           AND sp.deleted_at IS NULL \
           AND s.deleted_at IS NULL \
           AND p.deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(student_id)
}

pub(super) async fn live_student_exists_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    student_id: Uuid,
    for_update: bool,
) -> Result<bool, AppError> {
    let sql = if for_update {
        "SELECT id FROM students WHERE id = $1 AND deleted_at IS NULL FOR UPDATE"
    } else {
        "SELECT id FROM students WHERE id = $1 AND deleted_at IS NULL"
    };
    let found: Option<Uuid> = sqlx::query_scalar(sql)
        .bind(student_id)
        .fetch_optional(&mut **tx)
        .await?;
    Ok(found.is_some())
}

pub(super) async fn live_parent_exists_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    parent_id: Uuid,
) -> Result<bool, AppError> {
    let found: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM parents WHERE id = $1 AND deleted_at IS NULL")
            .bind(parent_id)
            .fetch_optional(&mut **tx)
            .await?;
    Ok(found.is_some())
}

pub(super) async fn pair_exists_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    student_id: Uuid,
    parent_id: Uuid,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS( \
           SELECT 1 FROM student_parents \
           WHERE student_id = $1 AND parent_id = $2 AND deleted_at IS NULL \
         )",
    )
    .bind(student_id)
    .bind(parent_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(exists)
}
