use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::domain::EmploymentTypeDto;

#[derive(FromRow)]
struct EmploymentTypeRow {
    id: Uuid,
    code: String,
    name: String,
}

impl From<EmploymentTypeRow> for EmploymentTypeDto {
    fn from(row: EmploymentTypeRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
        }
    }
}

fn ilike_pattern(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            let escaped = value
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_");
            format!("%{escaped}%")
        })
}

fn map_insert_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return AppError::conflict(
            "EMPLOYMENT_TYPE_CODE_EXISTS",
            "Kode jenis kepegawaian sudah digunakan",
        );
    }
    AppError::from(err)
}

pub(super) async fn list_paged(
    pool: &PgPool,
    search: Option<&str>,
    page: NormalizedPagination,
) -> Result<(Vec<EmploymentTypeDto>, i64), AppError> {
    let pattern = ilike_pattern(search);
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM employment_types
         WHERE deleted_at IS NULL
           AND ($1::text IS NULL OR code ILIKE $1 ESCAPE '\\' OR name ILIKE $1 ESCAPE '\\')",
    )
    .bind(&pattern)
    .fetch_one(pool)
    .await?;

    let rows: Vec<EmploymentTypeRow> = sqlx::query_as(
        "SELECT id, code, name
         FROM employment_types
         WHERE deleted_at IS NULL
           AND ($1::text IS NULL OR code ILIKE $1 ESCAPE '\\' OR name ILIKE $1 ESCAPE '\\')
         ORDER BY code ASC, id ASC
         LIMIT $2 OFFSET $3",
    )
    .bind(&pattern)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(pool)
    .await?;

    Ok((
        rows.into_iter().map(EmploymentTypeDto::from).collect(),
        total,
    ))
}

pub(super) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<EmploymentTypeDto, AppError> {
    let row: Option<EmploymentTypeRow> = sqlx::query_as(
        "SELECT id, code, name
         FROM employment_types
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    row.map(EmploymentTypeDto::from)
        .ok_or_else(|| AppError::not_found("Jenis kepegawaian tidak ditemukan"))
}

pub(super) async fn insert(
    pool: &PgPool,
    code: &str,
    name: &str,
) -> Result<EmploymentTypeDto, AppError> {
    let row: EmploymentTypeRow = sqlx::query_as(
        "INSERT INTO employment_types (code, name)
         VALUES ($1, $2)
         RETURNING id, code, name",
    )
    .bind(code)
    .bind(name)
    .fetch_one(pool)
    .await
    .map_err(map_insert_error)?;

    Ok(EmploymentTypeDto::from(row))
}

pub(super) async fn update_name(
    pool: &PgPool,
    id: Uuid,
    name: Option<&str>,
) -> Result<EmploymentTypeDto, AppError> {
    let row: Option<EmploymentTypeRow> = sqlx::query_as(
        "UPDATE employment_types
         SET name = COALESCE($2, name)
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, code, name",
    )
    .bind(id)
    .bind(name)
    .fetch_optional(pool)
    .await?;

    row.map(EmploymentTypeDto::from)
        .ok_or_else(|| AppError::not_found("Jenis kepegawaian tidak ditemukan"))
}

pub(super) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let affected = sqlx::query(
        "UPDATE employment_types
         SET deleted_at = now()
         WHERE id = $1
           AND deleted_at IS NULL
           AND NOT EXISTS (
               SELECT 1 FROM employees
               WHERE employment_type_id = $1 AND deleted_at IS NULL
           )",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();

    if affected == 0 {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM employment_types WHERE id = $1 AND deleted_at IS NULL)",
        )
        .bind(id)
        .fetch_one(pool)
        .await?;
        if exists {
            return Err(AppError::conflict(
                "EMPLOYMENT_TYPE_IN_USE",
                "Jenis kepegawaian masih digunakan oleh pegawai aktif",
            ));
        }
        return Err(AppError::not_found("Jenis kepegawaian tidak ditemukan"));
    }
    Ok(())
}
