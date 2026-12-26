use service_kit::sql::contains_pattern;
use std::collections::HashMap;

use service_kit::error::AppError;
use service_kit::pagination::NormalizedPagination;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::modules::assets::domain::{
    AssetUnitAssetRefDto, InventoryAssetUnitDto, InventoryRefSummaryDto,
};

#[derive(FromRow)]
struct UnitJoinedRow {
    id: Uuid,
    asset_id: Uuid,
    unit_number: String,
    barcode: Option<String>,
    current_book_value: i64,
    condition_id: Uuid,
    status_id: Uuid,
    location_id: Uuid,
    custodian_id: Option<Uuid>,
    notes: Option<String>,
    version: i32,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
    asset_number: String,
    asset_name: String,
    category_id: Uuid,
    category_code: String,
    category_name: String,
    condition_code: String,
    condition_name: String,
    status_code: String,
    status_name: String,
    location_code: String,
    location_name: String,
}

impl From<UnitJoinedRow> for InventoryAssetUnitDto {
    fn from(row: UnitJoinedRow) -> Self {
        Self {
            id: row.id,
            asset_id: row.asset_id,
            unit_number: row.unit_number,
            barcode: row.barcode,
            current_book_value: row.current_book_value,
            condition_id: row.condition_id,
            status_id: row.status_id,
            location_id: row.location_id,
            custodian_id: row.custodian_id,
            notes: row.notes,
            version: row.version,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
            asset: Some(AssetUnitAssetRefDto {
                id: row.asset_id,
                asset_number: row.asset_number,
                name: row.asset_name,
                category: Some(InventoryRefSummaryDto {
                    id: row.category_id,
                    code: row.category_code,
                    name: row.category_name,
                }),
            }),
            condition: Some(InventoryRefSummaryDto {
                id: row.condition_id,
                code: row.condition_code,
                name: row.condition_name,
            }),
            status: Some(InventoryRefSummaryDto {
                id: row.status_id,
                code: row.status_code,
                name: row.status_name,
            }),
            location: Some(InventoryRefSummaryDto {
                id: row.location_id,
                code: row.location_code,
                name: row.location_name,
            }),
        }
    }
}

const UNIT_SELECT_FROM: &str = "
    SELECT u.id, u.asset_id, u.unit_number, u.barcode, u.current_book_value,
           u.condition_id, u.status_id, u.location_id, u.custodian_id, u.notes,
           u.version, u.created_at, u.updated_at,
           a.asset_number AS asset_number, a.name AS asset_name,
           cat.id AS category_id, cat.code AS category_code, cat.name AS category_name,
           c.code AS condition_code, c.name AS condition_name,
           s.code AS status_code, s.name AS status_name,
           l.code AS location_code, l.name AS location_name
    FROM inventory_asset_units u
    JOIN inventory_assets a ON a.id = u.asset_id
    JOIN inventory_categories cat ON cat.id = a.category_id
    JOIN inventory_conditions c ON c.id = u.condition_id
    JOIN inventory_statuses s ON s.id = u.status_id
    JOIN inventory_locations l ON l.id = u.location_id";

const UNIT_LIST_WHERE: &str = "
    WHERE u.deleted_at IS NULL
      AND a.deleted_at IS NULL
      AND ($1::boolean IS NOT TRUE OR (s.allow_transactions AND c.is_usable))
      AND ($2::text IS NULL
           OR u.unit_number ILIKE $2 ESCAPE '\\'
           OR COALESCE(u.barcode, '') ILIKE $2 ESCAPE '\\'
           OR a.name ILIKE $2 ESCAPE '\\')";

pub(in crate::modules::assets) async fn list_units(
    conn: &mut PgConnection,
    lendable: Option<bool>,
    search: Option<&str>,
    page: NormalizedPagination,
) -> Result<(Vec<InventoryAssetUnitDto>, i64), AppError> {
    let pattern = contains_pattern(search);
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT COUNT(*)
         FROM inventory_asset_units u
         JOIN inventory_assets a ON a.id = u.asset_id
         JOIN inventory_statuses s ON s.id = u.status_id
         JOIN inventory_conditions c ON c.id = u.condition_id
         {UNIT_LIST_WHERE}"
    )))
    .bind(lendable)
    .bind(pattern.as_deref())
    .fetch_one(&mut *conn)
    .await?;

    let rows: Vec<UnitJoinedRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{UNIT_SELECT_FROM}
         {UNIT_LIST_WHERE}
         ORDER BY a.name ASC, u.unit_number ASC, u.id ASC
         LIMIT $3 OFFSET $4"
    )))
    .bind(lendable)
    .bind(pattern.as_deref())
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;

    Ok((
        rows.into_iter().map(InventoryAssetUnitDto::from).collect(),
        total,
    ))
}

pub(in crate::modules::assets) async fn list_units_for_asset(
    conn: &mut PgConnection,
    asset_id: Uuid,
) -> Result<Vec<InventoryAssetUnitDto>, AppError> {
    let rows: Vec<UnitJoinedRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{UNIT_SELECT_FROM}
         WHERE u.asset_id = $1 AND u.deleted_at IS NULL AND a.deleted_at IS NULL
         ORDER BY u.unit_number ASC, u.id ASC"
    )))
    .bind(asset_id)
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().map(InventoryAssetUnitDto::from).collect())
}

pub(in crate::modules::assets) async fn fetch_units_by_asset_ids(
    conn: &mut PgConnection,
    asset_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<InventoryAssetUnitDto>>, AppError> {
    if asset_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<UnitJoinedRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{UNIT_SELECT_FROM}
         WHERE u.asset_id = ANY($1) AND u.deleted_at IS NULL AND a.deleted_at IS NULL
         ORDER BY u.unit_number ASC, u.id ASC"
    )))
    .bind(asset_ids)
    .fetch_all(conn)
    .await?;
    let mut grouped: HashMap<Uuid, Vec<InventoryAssetUnitDto>> = HashMap::new();
    for row in rows {
        let mut dto = InventoryAssetUnitDto::from(row);
        dto.asset = None;
        grouped.entry(dto.asset_id).or_default().push(dto);
    }
    Ok(grouped)
}

pub(in crate::modules::assets) async fn get_unit(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<InventoryAssetUnitDto>, AppError> {
    let row: Option<UnitJoinedRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{UNIT_SELECT_FROM}
         WHERE u.id = $1 AND u.deleted_at IS NULL AND a.deleted_at IS NULL"
    )))
    .bind(id)
    .fetch_optional(conn)
    .await?;
    Ok(row.map(InventoryAssetUnitDto::from))
}
