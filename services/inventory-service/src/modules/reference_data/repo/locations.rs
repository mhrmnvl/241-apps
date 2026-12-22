use platform_core::error::AppError;
use platform_core::sql::contains_pattern;
use sqlx::{FromRow, PgExecutor, PgPool};
use uuid::Uuid;

use super::map_pg_delete_err;
use crate::modules::reference_data::domain::InventoryLocationDto;
use crate::modules::reference_data::use_cases::locations::{
    CreateLocationInput, UpdateLocationInput,
};

#[derive(FromRow)]
struct LocationRow {
    id: Uuid,
    code: String,
    name: String,
    building: Option<String>,
    room: Option<String>,
    rack: Option<String>,
    description: Option<String>,
    created_at: jiff_sqlx::Timestamp,
}

impl From<LocationRow> for InventoryLocationDto {
    fn from(row: LocationRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
            building: row.building,
            room: row.room,
            rack: row.rack,
            description: row.description,
            created_at: row.created_at.to_jiff(),
        }
    }
}

pub(in crate::modules::reference_data) async fn list<'e, E: PgExecutor<'e>>(
    executor: E,
    search: Option<&str>,
) -> Result<Vec<InventoryLocationDto>, AppError> {
    let pattern = contains_pattern(search);
    let rows: Vec<LocationRow> = sqlx::query_as(
        "SELECT id, code, name, building, room, rack, description, created_at
         FROM inventory_locations
         WHERE ($1::text IS NULL
            OR code ILIKE $1 ESCAPE '\\'
            OR name ILIKE $1 ESCAPE '\\'
            OR COALESCE(building, '') ILIKE $1 ESCAPE '\\'
            OR COALESCE(room, '') ILIKE $1 ESCAPE '\\')
         ORDER BY name ASC, id ASC",
    )
    .bind(pattern)
    .fetch_all(executor)
    .await?;
    Ok(rows.into_iter().map(InventoryLocationDto::from).collect())
}

pub(in crate::modules::reference_data) async fn insert(
    pool: &PgPool,
    input: &CreateLocationInput,
) -> Result<InventoryLocationDto, AppError> {
    let row: LocationRow = sqlx::query_as(
        "INSERT INTO inventory_locations (code, name, building, room, rack, description)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id, code, name, building, room, rack, description, created_at",
    )
    .bind(&input.code)
    .bind(&input.name)
    .bind(&input.building)
    .bind(&input.room)
    .bind(&input.rack)
    .bind(&input.description)
    .fetch_one(pool)
    .await?;
    Ok(InventoryLocationDto::from(row))
}

pub(in crate::modules::reference_data) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &UpdateLocationInput,
) -> Result<InventoryLocationDto, AppError> {
    let row: Option<LocationRow> = sqlx::query_as(
        "UPDATE inventory_locations
         SET code = COALESCE($2, code),
             name = COALESCE($3, name),
             building = CASE WHEN $4 THEN $5 ELSE building END,
             room = CASE WHEN $6 THEN $7 ELSE room END,
             rack = CASE WHEN $8 THEN $9 ELSE rack END,
             description = CASE WHEN $10 THEN $11 ELSE description END
         WHERE id = $1
         RETURNING id, code, name, building, room, rack, description, created_at",
    )
    .bind(id)
    .bind(&input.code)
    .bind(&input.name)
    .bind(input.building.is_changed())
    .bind(input.building.value())
    .bind(input.room.is_changed())
    .bind(input.room.value())
    .bind(input.rack.is_changed())
    .bind(input.rack.value())
    .bind(input.description.is_changed())
    .bind(input.description.value())
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("Lokasi inventaris tidak ditemukan"))?;
    Ok(InventoryLocationDto::from(row))
}

pub(in crate::modules::reference_data) async fn delete(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    let affected = sqlx::query("DELETE FROM inventory_locations WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(map_pg_delete_err)?
        .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found("Lokasi inventaris tidak ditemukan"));
    }
    Ok(())
}
