use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use super::unit_counts::fetch_unit_counts;
use super::unit_queries::fetch_units_by_asset_ids;
use crate::modules::assets::domain::{
    InventoryAssetCountDto, InventoryAssetDto, InventoryAssetUnitDto, InventoryRefSummaryDto,
};

pub(in crate::modules::assets) struct AssetFilter {
    pub keyword_pattern: Option<String>,
    pub category_id: Option<Uuid>,
    pub location_id: Option<Uuid>,
    pub status_id: Option<Uuid>,
    pub condition_id: Option<Uuid>,
    pub funding_source_id: Option<Uuid>,
}

#[derive(FromRow)]
struct AssetJoinedRow {
    id: Uuid,
    asset_number: String,
    name: String,
    category_id: Uuid,
    funding_source_id: Option<Uuid>,
    brand: Option<String>,
    model: Option<String>,
    purchase_date: jiff_sqlx::Date,
    purchase_price: i64,
    useful_life_months: i32,
    notes: Option<String>,
    image_url: Option<String>,
    version: i32,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
    category_code: String,
    category_name: String,
    funding_source_code: Option<String>,
    funding_source_name: Option<String>,
}

const ASSET_SELECT_FROM: &str = "
    SELECT a.id, a.asset_number, a.name, a.category_id, a.funding_source_id,
           a.brand, a.model, a.purchase_date, a.purchase_price, a.useful_life_months,
           a.notes, a.image_url, a.version, a.created_at, a.updated_at,
           c.code AS category_code, c.name AS category_name,
           fs.code AS funding_source_code, fs.name AS funding_source_name
    FROM inventory_assets a
    JOIN inventory_categories c ON c.id = a.category_id
    LEFT JOIN inventory_funding_sources fs ON fs.id = a.funding_source_id";

const ASSET_LIST_WHERE: &str = "
    WHERE a.deleted_at IS NULL
      AND ($2::uuid IS NULL OR a.category_id = $2)
      AND ($3::uuid IS NULL OR a.funding_source_id = $3)
      AND ($1::text IS NULL
           OR a.name ILIKE $1 ESCAPE '\\'
           OR a.asset_number ILIKE $1 ESCAPE '\\'
           OR COALESCE(a.brand, '') ILIKE $1 ESCAPE '\\'
           OR COALESCE(a.model, '') ILIKE $1 ESCAPE '\\'
           OR EXISTS (
               SELECT 1 FROM inventory_asset_units ku
               WHERE ku.asset_id = a.id
                 AND ku.deleted_at IS NULL
                 AND (ku.unit_number ILIKE $1 ESCAPE '\\'
                      OR COALESCE(ku.barcode, '') ILIKE $1 ESCAPE '\\')
           ))
      AND (($4::uuid IS NULL AND $5::uuid IS NULL AND $6::uuid IS NULL)
           OR EXISTS (
               SELECT 1 FROM inventory_asset_units fu
               WHERE fu.asset_id = a.id
                 AND fu.deleted_at IS NULL
                 AND ($4::uuid IS NULL OR fu.location_id = $4)
                 AND ($5::uuid IS NULL OR fu.status_id = $5)
                 AND ($6::uuid IS NULL OR fu.condition_id = $6)
           ))";

fn assemble_asset(
    row: AssetJoinedRow,
    units: Vec<InventoryAssetUnitDto>,
    count: InventoryAssetCountDto,
) -> InventoryAssetDto {
    let funding_source = match (
        row.funding_source_id,
        row.funding_source_code,
        row.funding_source_name,
    ) {
        (Some(id), Some(code), Some(name)) => Some(InventoryRefSummaryDto { id, code, name }),
        _ => None,
    };
    InventoryAssetDto {
        id: row.id,
        asset_number: row.asset_number,
        name: row.name,
        category_id: row.category_id,
        funding_source_id: row.funding_source_id,
        brand: row.brand,
        model: row.model,
        purchase_date: row.purchase_date.to_jiff(),
        purchase_price: row.purchase_price,
        useful_life_months: row.useful_life_months,
        notes: row.notes,
        image_url: row.image_url,
        version: row.version,
        created_at: row.created_at.to_jiff(),
        updated_at: row.updated_at.to_jiff(),
        category: Some(InventoryRefSummaryDto {
            id: row.category_id,
            code: row.category_code,
            name: row.category_name,
        }),
        funding_source,
        units,
        count,
    }
}

async fn count_assets(conn: &mut PgConnection, filter: &AssetFilter) -> Result<i64, AppError> {
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT COUNT(*) FROM inventory_assets a {ASSET_LIST_WHERE}"
    )))
    .bind(filter.keyword_pattern.as_deref())
    .bind(filter.category_id)
    .bind(filter.funding_source_id)
    .bind(filter.location_id)
    .bind(filter.status_id)
    .bind(filter.condition_id)
    .fetch_one(conn)
    .await?;
    Ok(total)
}

async fn fetch_asset_rows(
    conn: &mut PgConnection,
    filter: &AssetFilter,
    page: NormalizedPagination,
) -> Result<Vec<AssetJoinedRow>, AppError> {
    let rows: Vec<AssetJoinedRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{ASSET_SELECT_FROM}
         {ASSET_LIST_WHERE}
         ORDER BY a.created_at DESC, a.id ASC
         LIMIT $7 OFFSET $8"
    )))
    .bind(filter.keyword_pattern.as_deref())
    .bind(filter.category_id)
    .bind(filter.funding_source_id)
    .bind(filter.location_id)
    .bind(filter.status_id)
    .bind(filter.condition_id)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(conn)
    .await?;
    Ok(rows)
}

pub(in crate::modules::assets) async fn list_assets(
    conn: &mut PgConnection,
    filter: &AssetFilter,
    page: NormalizedPagination,
    include_units: bool,
) -> Result<(Vec<InventoryAssetDto>, i64), AppError> {
    let total = count_assets(&mut *conn, filter).await?;
    let rows = fetch_asset_rows(&mut *conn, filter, page).await?;
    let asset_ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let mut counts = fetch_unit_counts(&mut *conn, &asset_ids).await?;
    let unit_owners: &[Uuid] = if include_units { &asset_ids } else { &[] };
    let mut units_map = fetch_units_by_asset_ids(conn, unit_owners).await?;
    let items = rows
        .into_iter()
        .map(|row| {
            let units = units_map.remove(&row.id).unwrap_or_default();
            let count = counts.remove(&row.id).unwrap_or_default();
            assemble_asset(row, units, count)
        })
        .collect();
    Ok((items, total))
}

pub(in crate::modules::assets) async fn get_asset(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<InventoryAssetDto>, AppError> {
    let row: Option<AssetJoinedRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{ASSET_SELECT_FROM} WHERE a.id = $1 AND a.deleted_at IS NULL"
    )))
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let mut counts = fetch_unit_counts(&mut *conn, &[row.id]).await?;
    let mut units_map = fetch_units_by_asset_ids(conn, &[row.id]).await?;
    let units = units_map.remove(&row.id).unwrap_or_default();
    let count = counts.remove(&row.id).unwrap_or_default();
    Ok(Some(assemble_asset(row, units, count)))
}
