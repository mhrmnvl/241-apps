use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use platform_core::sql::contains_pattern;
use sqlx::{AssertSqlSafe, FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::domain::{ListPositionsFilter, PositionDto};
use crate::modules::position_categories::domain::PositionCategoryDto;

const POSITION_SELECT: &str = "
    SELECT p.id, p.name, p.is_active,
           c.id AS category_id, c.code AS category_code, c.name AS category_name
    FROM positions p
    JOIN position_categories c ON c.id = p.category_id AND c.deleted_at IS NULL
";

const LIST_WHERE: &str = "
    WHERE p.deleted_at IS NULL
      AND ($1::text IS NULL OR p.name ILIKE $1 ESCAPE '\\')
      AND ($2::uuid IS NULL OR p.category_id = $2)
      AND ($3::bool IS NULL OR p.is_active = $3)
";

#[derive(FromRow)]
struct PositionRow {
    id: Uuid,
    name: String,
    is_active: bool,
    category_id: Uuid,
    category_code: String,
    category_name: String,
}

impl From<PositionRow> for PositionDto {
    fn from(row: PositionRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            is_active: row.is_active,
            category: PositionCategoryDto {
                id: row.category_id,
                code: row.category_code,
                name: row.category_name,
            },
        }
    }
}

fn map_unique_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return AppError::conflict("POSITION_NAME_EXISTS", "Nama jabatan sudah digunakan");
    }
    AppError::from(err)
}

async fn lock_active_category(
    tx: &mut Transaction<'_, Postgres>,
    category_id: Uuid,
) -> Result<(), AppError> {
    let locked: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM position_categories WHERE id = $1 AND deleted_at IS NULL FOR SHARE",
    )
    .bind(category_id)
    .fetch_optional(&mut **tx)
    .await?;
    if locked.is_none() {
        return Err(AppError::not_found("Kategori jabatan tidak ditemukan"));
    }
    Ok(())
}

pub(super) async fn list_paged(
    pool: &PgPool,
    filter: &ListPositionsFilter,
    page: NormalizedPagination,
) -> Result<(Vec<PositionDto>, i64), AppError> {
    let pattern = contains_pattern(filter.search.as_deref());
    let count_sql = format!(
        "SELECT COUNT(*) FROM positions p \
         JOIN position_categories c ON c.id = p.category_id AND c.deleted_at IS NULL \
         {LIST_WHERE}"
    );
    let total: i64 = sqlx::query_scalar(AssertSqlSafe(count_sql))
        .bind(&pattern)
        .bind(filter.category_id)
        .bind(filter.is_active)
        .fetch_one(pool)
        .await?;

    let list_sql =
        format!("{POSITION_SELECT} {LIST_WHERE} ORDER BY p.name ASC, p.id ASC LIMIT $4 OFFSET $5");
    let rows: Vec<PositionRow> = sqlx::query_as(AssertSqlSafe(list_sql))
        .bind(&pattern)
        .bind(filter.category_id)
        .bind(filter.is_active)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;

    Ok((rows.into_iter().map(PositionDto::from).collect(), total))
}

pub(super) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<PositionDto, AppError> {
    let sql = AssertSqlSafe(format!(
        "{POSITION_SELECT} WHERE p.id = $1 AND p.deleted_at IS NULL"
    ));
    let row: Option<PositionRow> = sqlx::query_as(sql).bind(id).fetch_optional(pool).await?;
    row.map(PositionDto::from)
        .ok_or_else(|| AppError::not_found("Jabatan tidak ditemukan"))
}

pub(super) async fn insert(
    pool: &PgPool,
    name: &str,
    category_id: Uuid,
    is_active: bool,
) -> Result<PositionDto, AppError> {
    let mut tx = pool.begin().await?;
    lock_active_category(&mut tx, category_id).await?;
    let row: PositionRow = sqlx::query_as(
        "WITH inserted AS (
             INSERT INTO positions (name, category_id, is_active) VALUES ($1, $2, $3)
             RETURNING id, name, category_id, is_active
         )
         SELECT i.id, i.name, i.is_active,
                c.id AS category_id, c.code AS category_code, c.name AS category_name
         FROM inserted i
         JOIN position_categories c ON c.id = i.category_id AND c.deleted_at IS NULL",
    )
    .bind(name)
    .bind(category_id)
    .bind(is_active)
    .fetch_one(&mut *tx)
    .await
    .map_err(map_unique_error)?;
    tx.commit().await?;
    Ok(PositionDto::from(row))
}

pub(super) async fn update(
    pool: &PgPool,
    id: Uuid,
    name: Option<&str>,
    category_id: Option<Uuid>,
    is_active: Option<bool>,
) -> Result<PositionDto, AppError> {
    let mut tx = pool.begin().await?;
    if let Some(cat_id) = category_id {
        lock_active_category(&mut tx, cat_id).await?;
    }
    let row: Option<PositionRow> = sqlx::query_as(
        "WITH updated AS (
             UPDATE positions
             SET name = COALESCE($2, name),
                 category_id = COALESCE($3, category_id),
                 is_active = COALESCE($4, is_active)
             WHERE id = $1 AND deleted_at IS NULL
             RETURNING id, name, category_id, is_active
         )
         SELECT u.id, u.name, u.is_active,
                c.id AS category_id, c.code AS category_code, c.name AS category_name
         FROM updated u
         JOIN position_categories c ON c.id = u.category_id AND c.deleted_at IS NULL",
    )
    .bind(id)
    .bind(name)
    .bind(category_id)
    .bind(is_active)
    .fetch_optional(&mut *tx)
    .await
    .map_err(map_unique_error)?;
    let row = row.ok_or_else(|| AppError::not_found("Jabatan tidak ditemukan"))?;
    tx.commit().await?;
    Ok(PositionDto::from(row))
}

pub(super) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let locked: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM positions WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    if locked.is_none() {
        return Err(AppError::not_found("Jabatan tidak ditemukan"));
    }
    let in_use: bool = sqlx::query_scalar(
        "SELECT EXISTS(
             SELECT 1 FROM employee_positions ep
             JOIN employees e ON e.id = ep.employee_id AND e.deleted_at IS NULL
             WHERE ep.position_id = $1 AND ep.deleted_at IS NULL
         )",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if in_use {
        return Err(AppError::conflict(
            "POSITION_IN_USE",
            "Jabatan masih digunakan oleh penugasan pegawai aktif",
        ));
    }
    sqlx::query("UPDATE positions SET deleted_at = now() WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
