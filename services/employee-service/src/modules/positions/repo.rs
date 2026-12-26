use service_kit::error::AppError;
use service_kit::pagination::NormalizedPagination;
use service_kit::sql::contains_pattern;
use service_kit::stored_as_text;
use sqlx::{AssertSqlSafe, FromRow, PgExecutor, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::domain::{
    CreatePositionInput, ListPositionsFilter, OfficialCode, PositionDto, UpdatePositionInput,
};
use crate::modules::position_categories::domain::PositionCategoryDto;

const POSITION_SELECT: &str = "
    SELECT p.id, p.name, p.code::text AS code, p.is_active,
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

stored_as_text!(OfficialCode);

#[derive(FromRow)]
struct PositionRow {
    id: Uuid,
    name: String,
    code: Option<OfficialCode>,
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
            code: row.code,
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
        if db_err.constraint() == Some("positions_code_active_key") {
            return AppError::conflict("POSITION_CODE_EXISTS");
        }
        return AppError::conflict("POSITION_NAME_EXISTS");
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
        return Err(AppError::not_found("POSITION_CATEGORY_NOT_FOUND"));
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

pub(super) async fn find_by_id(db: impl PgExecutor<'_>, id: Uuid) -> Result<PositionDto, AppError> {
    let sql = AssertSqlSafe(format!(
        "{POSITION_SELECT} WHERE p.id = $1 AND p.deleted_at IS NULL"
    ));
    let row: Option<PositionRow> = sqlx::query_as(sql).bind(id).fetch_optional(db).await?;
    row.map(PositionDto::from)
        .ok_or_else(|| AppError::not_found("POSITION_NOT_FOUND"))
}

pub(super) async fn insert(
    pool: &PgPool,
    name: &str,
    input: &CreatePositionInput,
) -> Result<PositionDto, AppError> {
    let mut tx = pool.begin().await?;
    lock_active_category(&mut tx, input.category_id).await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO positions (name, category_id, is_active, code)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(name)
    .bind(input.category_id)
    .bind(input.is_active.unwrap_or(true))
    .bind(input.code)
    .fetch_one(&mut *tx)
    .await
    .map_err(map_unique_error)?;
    let position = find_by_id(&mut *tx, id).await?;
    tx.commit().await?;
    Ok(position)
}

pub(super) async fn update(
    pool: &PgPool,
    id: Uuid,
    name: Option<&str>,
    input: &UpdatePositionInput,
) -> Result<PositionDto, AppError> {
    let mut tx = pool.begin().await?;
    if let Some(cat_id) = input.category_id {
        lock_active_category(&mut tx, cat_id).await?;
    }
    sqlx::query(
        "UPDATE positions
         SET name = COALESCE($2, name),
             category_id = COALESCE($3, category_id),
             is_active = COALESCE($4, is_active),
             code = CASE WHEN $5 THEN $6 ELSE code END
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(name)
    .bind(input.category_id)
    .bind(input.is_active)
    .bind(input.code.is_changed())
    .bind(input.code.value())
    .execute(&mut *tx)
    .await
    .map_err(map_unique_error)?;
    let position = find_by_id(&mut *tx, id).await?;
    tx.commit().await?;
    Ok(position)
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
        return Err(AppError::not_found("POSITION_NOT_FOUND"));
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
        return Err(AppError::conflict("POSITION_IN_USE"));
    }
    sqlx::query("UPDATE positions SET deleted_at = now() WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
