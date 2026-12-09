use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::school_units::sub_domain::SchoolUnitTypeItemResponseDto;

#[derive(FromRow)]
struct UnitTypeRow {
    id: Uuid,
    code: String,
    name: String,
    is_active: bool,
}

impl From<UnitTypeRow> for SchoolUnitTypeItemResponseDto {
    fn from(r: UnitTypeRow) -> Self {
        Self {
            id: r.id.to_string(),
            code: r.code,
            name: r.name,
            is_active: r.is_active,
        }
    }
}

pub async fn list_unit_types(
    pool: &PgPool,
) -> Result<Vec<SchoolUnitTypeItemResponseDto>, AppError> {
    let rows: Vec<UnitTypeRow> = sqlx::query_as(
        "SELECT id, code, name, is_active FROM school_unit_types ORDER BY name ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn find_unit_type_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<SchoolUnitTypeItemResponseDto>, AppError> {
    let row: Option<UnitTypeRow> =
        sqlx::query_as("SELECT id, code, name, is_active FROM school_unit_types WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    Ok(row.map(Into::into))
}

pub async fn create_unit_type(
    pool: &PgPool,
    code: &str,
    name: &str,
    is_active: bool,
) -> Result<SchoolUnitTypeItemResponseDto, AppError> {
    let row: Result<UnitTypeRow, sqlx::Error> = sqlx::query_as(
        "INSERT INTO school_unit_types (code, name, is_active)
         VALUES ($1, $2, $3)
         RETURNING id, code, name, is_active",
    )
    .bind(code)
    .bind(name)
    .bind(is_active)
    .fetch_one(pool)
    .await;
    match row {
        Ok(r) => Ok(r.into()),
        Err(err) if is_unique(&err) => Err(AppError::conflict(
            "SCHOOL_UNIT_TYPE_EXISTS",
            "School unit type code already exists",
        )),
        Err(err) => Err(err.into()),
    }
}

pub async fn update_unit_type(
    pool: &PgPool,
    id: Uuid,
    name: &str,
    is_active: Option<bool>,
) -> Result<Option<SchoolUnitTypeItemResponseDto>, AppError> {
    let row: Option<UnitTypeRow> = sqlx::query_as(
        "UPDATE school_unit_types
         SET name = $2, is_active = COALESCE($3, is_active)
         WHERE id = $1
         RETURNING id, code, name, is_active",
    )
    .bind(id)
    .bind(name)
    .bind(is_active)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub async fn delete_unit_type(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let affected = sqlx::query("DELETE FROM school_unit_types WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected();
    Ok(affected > 0)
}

fn is_unique(err: &sqlx::Error) -> bool {
    matches!(
        err,
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505")
    )
}
