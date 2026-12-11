pub(super) mod history_queries;
pub(super) mod loan_commands;
pub(super) mod loan_queries;
pub(super) mod return_commands;

use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::modules::circulation::domain::{CirculationUnitAssetDto, CirculationUnitDto};
use crate::modules::reference_data::domain::{
    InventoryConditionDto, InventoryLocationDto, InventoryStatusDto, InventoryStatusKey,
};

#[derive(FromRow)]
struct CirculationUnitRow {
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
    a_number: String,
    a_name: String,
    a_category_id: Uuid,
    a_brand: Option<String>,
    a_model: Option<String>,
    a_purchase_date: jiff_sqlx::Date,
    a_purchase_price: i64,
    a_useful_life_months: i32,
    a_funding_source_id: Option<Uuid>,
    a_image_url: Option<String>,
    a_notes: Option<String>,
    a_version: i32,
    a_created_at: jiff_sqlx::Timestamp,
    a_updated_at: jiff_sqlx::Timestamp,
    l_code: String,
    l_name: String,
    l_building: Option<String>,
    l_room: Option<String>,
    l_rack: Option<String>,
    l_description: Option<String>,
    l_created_at: jiff_sqlx::Timestamp,
    s_code: String,
    s_name: String,
    s_allow_transactions: bool,
    s_system_key: Option<String>,
    s_created_at: jiff_sqlx::Timestamp,
    c_code: String,
    c_name: String,
    c_is_usable: bool,
    c_created_at: jiff_sqlx::Timestamp,
}

fn build_asset_dto(r: &CirculationUnitRow) -> CirculationUnitAssetDto {
    CirculationUnitAssetDto {
        id: r.asset_id,
        asset_number: r.a_number.clone(),
        name: r.a_name.clone(),
        category_id: r.a_category_id,
        brand: r.a_brand.clone(),
        model: r.a_model.clone(),
        purchase_date: r.a_purchase_date.to_jiff(),
        purchase_price: r.a_purchase_price,
        useful_life_months: r.a_useful_life_months,
        funding_source_id: r.a_funding_source_id,
        image_url: r.a_image_url.clone(),
        notes: r.a_notes.clone(),
        version: r.a_version,
        created_at: r.a_created_at.to_jiff(),
        updated_at: r.a_updated_at.to_jiff(),
    }
}

fn build_unit_refs(
    r: &CirculationUnitRow,
) -> Result<
    (
        InventoryLocationDto,
        InventoryStatusDto,
        InventoryConditionDto,
    ),
    AppError,
> {
    let system_key = r
        .s_system_key
        .as_deref()
        .map(InventoryStatusKey::from_db)
        .transpose()?;
    let loc = InventoryLocationDto {
        id: r.location_id,
        code: r.l_code.clone(),
        name: r.l_name.clone(),
        building: r.l_building.clone(),
        room: r.l_room.clone(),
        rack: r.l_rack.clone(),
        description: r.l_description.clone(),
        created_at: r.l_created_at.to_jiff(),
    };
    let status = InventoryStatusDto {
        id: r.status_id,
        code: r.s_code.clone(),
        name: r.s_name.clone(),
        allow_transactions: r.s_allow_transactions,
        system_key,
        created_at: r.s_created_at.to_jiff(),
    };
    let cond = InventoryConditionDto {
        id: r.condition_id,
        code: r.c_code.clone(),
        name: r.c_name.clone(),
        is_usable: r.c_is_usable,
        created_at: r.c_created_at.to_jiff(),
    };
    Ok((loc, status, cond))
}

fn build_unit_dto(r: CirculationUnitRow) -> Result<CirculationUnitDto, AppError> {
    let asset = build_asset_dto(&r);
    let (location, status, condition) = build_unit_refs(&r)?;
    Ok(CirculationUnitDto {
        id: r.id,
        asset_id: r.asset_id,
        unit_number: r.unit_number,
        barcode: r.barcode,
        current_book_value: r.current_book_value,
        condition_id: r.condition_id,
        status_id: r.status_id,
        location_id: r.location_id,
        custodian_id: r.custodian_id,
        notes: r.notes,
        version: r.version,
        created_at: r.created_at.to_jiff(),
        updated_at: r.updated_at.to_jiff(),
        asset: Some(asset),
        location: Some(location),
        status: Some(status),
        condition: Some(condition),
    })
}

pub(super) async fn fetch_live_circulation_units(
    conn: &mut PgConnection,
    unit_ids: &[Uuid],
) -> Result<HashMap<Uuid, CirculationUnitDto>, AppError> {
    if unit_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<CirculationUnitRow> = sqlx::query_as(
        "SELECT u.id, u.asset_id, u.unit_number, u.barcode, u.current_book_value,
                u.condition_id, u.status_id, u.location_id, u.custodian_id, u.notes,
                u.version, u.created_at, u.updated_at,
                a.asset_number AS a_number, a.name AS a_name, a.category_id AS a_category_id,
                a.brand AS a_brand, a.model AS a_model, a.purchase_date AS a_purchase_date,
                a.purchase_price AS a_purchase_price, a.useful_life_months AS a_useful_life_months,
                a.funding_source_id AS a_funding_source_id, a.image_url AS a_image_url,
                a.notes AS a_notes, a.version AS a_version,
                a.created_at AS a_created_at, a.updated_at AS a_updated_at,
                l.code AS l_code, l.name AS l_name, l.building AS l_building,
                l.room AS l_room, l.rack AS l_rack, l.description AS l_description,
                l.created_at AS l_created_at,
                s.code AS s_code, s.name AS s_name, s.allow_transactions AS s_allow_transactions,
                s.system_key AS s_system_key, s.created_at AS s_created_at,
                c.code AS c_code, c.name AS c_name, c.is_usable AS c_is_usable,
                c.created_at AS c_created_at
         FROM inventory_asset_units u
         JOIN inventory_assets a ON a.id = u.asset_id
         JOIN inventory_locations l ON l.id = u.location_id
         JOIN inventory_statuses s ON s.id = u.status_id
         JOIN inventory_conditions c ON c.id = u.condition_id
         WHERE u.id = ANY($1)
           AND u.deleted_at IS NULL
           AND a.deleted_at IS NULL",
    )
    .bind(unit_ids)
    .fetch_all(conn)
    .await?;

    let mut map = HashMap::with_capacity(rows.len());
    for row in rows {
        let dto = build_unit_dto(row)?;
        map.insert(dto.id, dto);
    }
    Ok(map)
}
